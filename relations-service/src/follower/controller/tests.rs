use super::*;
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
