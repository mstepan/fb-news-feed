use super::*;
use crate::{
    follower::{Change, Relationship, RelationshipStore},
    jwt::Identity,
    user::{User, UserStore},
};
use axum::http::HeaderMap;
use axum::{
    body::Body,
    http::{Request, header::AUTHORIZATION},
};
use std::sync::Mutex;
use tower::ServiceExt;

struct MockIdentity;

#[async_trait::async_trait]
impl Identity for MockIdentity {
    async fn subject(&self, headers: &HeaderMap) -> Result<String, StatusCode> {
        match headers.get(AUTHORIZATION).and_then(|v| v.to_str().ok()) {
            Some("Bearer valid") => Ok("alice".into()),
            Some("Bearer unavailable") => Err(StatusCode::SERVICE_UNAVAILABLE),
            _ => Err(StatusCode::UNAUTHORIZED),
        }
    }
}

#[derive(Clone, Default)]
struct MockStore(Arc<Mutex<Vec<Change>>>);

#[async_trait::async_trait]
impl RelationshipStore for MockStore {
    async fn apply(
        &self,
        change: Change,
        relationship: Relationship<'_>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        assert_eq!(relationship.follower, "alice");
        if relationship.target == "unavailable" {
            return Err("database unavailable".into());
        }
        assert_eq!(relationship.target, "bob");
        self.0.lock().unwrap().push(change);
        Ok(())
    }
}

async fn request(app: &Router, method: &str, target: &str, token: &str) -> StatusCode {
    let req = Request::builder()
        .method(method)
        .uri(format!("/users/{target}/follow"))
        .header(AUTHORIZATION, token)
        .body(Body::empty())
        .unwrap();
    app.clone().oneshot(req).await.unwrap().status()
}

#[tokio::test]
async fn routes_follow_and_unfollow_for_the_authenticated_user() {
    let store = MockStore::default();
    let app = router(MockIdentity, store.clone());
    for method in ["PUT", "DELETE"] {
        assert_eq!(request(&app, method, "bob", "Bearer valid").await, 204);
    }
    assert_eq!(*store.0.lock().unwrap(), [Change::Follow, Change::Unfollow]);
}

#[tokio::test]
async fn rejects_invalid_requests_and_maps_dependency_errors() {
    let store = MockStore::default();
    let app = router(MockIdentity, store.clone());
    for method in ["PUT", "DELETE"] {
        for (target, token, expected) in [
            ("bob", "invalid", 401),
            ("bob", "Bearer unavailable", 503),
            ("alice", "Bearer valid", 400),
            ("%20", "Bearer valid", 400),
            ("unavailable", "Bearer valid", 503),
        ] {
            assert_eq!(request(&app, method, target, token).await, expected);
        }
    }
    assert!(store.0.lock().unwrap().is_empty());
}

#[async_trait::async_trait]
impl UserStore for MockStore {
    async fn exists(&self, id: &str) -> Result<bool, DbError> {
        Ok(id != "missing")
    }
    async fn insert_if_absent(&self, user: &User) -> Result<bool, DbError> {
        match user.user_id.as_str() {
            "unavailable" => Err("database unavailable".into()),
            "bob" => Ok(false),
            _ => Ok(true),
        }
    }
}

async fn register(app: &Router, token: &str, body: &str) -> StatusCode {
    let req = Request::post("/users")
        .header(AUTHORIZATION, token)
        .header("content-type", "application/json")
        .body(Body::from(body.to_owned()))
        .unwrap();
    app.clone().oneshot(req).await.unwrap().status()
}

#[tokio::test]
async fn registration_contract() {
    let app = router(MockIdentity, MockStore::default());
    let valid = r#"{"user_id":"user_42","name":"Alice","type":"Normal"}"#;
    for (token, expected) in [
        ("invalid", 401),
        ("Bearer unavailable", 503),
        ("Bearer valid", 201),
    ] {
        assert_eq!(register(&app, token, valid).await, expected);
    }
    for (from, to, status) in [
        ("Normal", "Celebrity", 201),
        ("Normal", "normal", 400),
        ("Normal", "Admin", 400),
        ("user_42", "", 400),
        ("user_42", "Bob", 400),
        ("user_42", "a-b", 400),
        ("user_42", "bob", 409),
        ("user_42", "unavailable", 503),
        ("Alice", "  ", 400),
        (r#","type":"Normal""#, "", 400),
        ("{", "", 400),
    ] {
        assert_eq!(
            register(&app, "Bearer valid", &valid.replace(from, to)).await,
            status,
            "{from} -> {to}"
        );
    }
    assert_eq!(request(&app, "PUT", "missing", "Bearer valid").await, 404);
}

#[tokio::test]
#[ignore = "requires an initialized local ScyllaDB"]
async fn concurrent_registration_and_follow() {
    use crate::store::Store;
    let url = std::env::var("SCYLLADB_URL").unwrap_or_else(|_| "127.0.0.1:9042".into());
    let app = router(MockIdentity, Store::connect(&url).await.unwrap());
    let store = Store::connect(&url).await.unwrap();
    let db = &store.session;
    let id = format!(
        "test_{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    let token = "Bearer valid";
    assert_eq!(request(&app, "PUT", &id, token).await, 404);
    for query in [
        "SELECT user_id FROM fb.user_following WHERE user_id='alice' AND following_id=?",
        "SELECT user_id FROM fb.user_followers WHERE user_id=? AND follower_id='alice'",
    ] {
        assert_eq!(
            db.query_unpaged(query, (&id,))
                .await
                .unwrap()
                .into_rows_result()
                .unwrap()
                .rows_num(),
            0
        );
    }
    assert_eq!(request(&app, "DELETE", &id, token).await, 204);
    let body = format!(r#"{{"user_id":"{id}","name":"Test","type":"Celebrity"}}"#);
    let (a, b) = tokio::join!(register(&app, token, &body), register(&app, token, &body));
    assert_eq!([a.min(b), a.max(b)], [201, 409]);
    assert_eq!(
        register(
            &app,
            token,
            &body
                .replace("Celebrity", "Normal")
                .replace("Test", "Changed")
        )
        .await,
        409
    );
    let profile = db
        .query_unpaged("SELECT name,type FROM fb.user_info WHERE user_id=?", (&id,))
        .await
        .unwrap()
        .into_rows_result()
        .unwrap()
        .single_row::<(String, String)>()
        .unwrap();
    assert_eq!(profile, ("Test".into(), "Celebrity".into()));
    assert_eq!(request(&app, "PUT", &id, token).await, 204);
    assert_eq!(request(&app, "DELETE", &id, token).await, 204);
    db.query_unpaged("DELETE FROM fb.user_info WHERE user_id=?", (&id,))
        .await
        .unwrap();
}
