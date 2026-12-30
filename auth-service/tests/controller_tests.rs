use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
    response::Response,
};
use ed25519_compact::PublicKey;
use jwt_compact::{alg::Ed25519, jwk::JsonWebKey, prelude::*};
use tower::ServiceExt;

use auth_service::{AuthApplicationService, Client, InMemoryClientRepo, TokenSignerImpl, router};
use serde_json::{Value, json};

fn app_with_clients(clients: InMemoryClientRepo) -> Router {
    router(AuthApplicationService::new(
        clients,
        TokenSignerImpl::generate(),
    ))
}

fn app() -> Router {
    app_with_clients(InMemoryClientRepo::new([
        Client {
            id: "feed".into(),
            secret: "test-secret".into(),
        },
        Client {
            id: "posts".into(),
            secret: "posts-secret".into(),
        },
    ]))
}

async fn request_token(app: Router, credentials: Value) -> Response {
    app.oneshot(
        Request::post("/auth/token")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(credentials.to_string()))
            .unwrap(),
    )
    .await
    .unwrap()
}

async fn body(response: Response) -> Value {
    let bytes = to_bytes(response.into_body(), 8192).await.unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

#[tokio::test]
async fn health_is_available_without_a_client() {
    let response = app_with_clients(InMemoryClientRepo::default())
        .oneshot(Request::get("/health").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(to_bytes(response.into_body(), 16).await.unwrap(), "ok");
}

#[tokio::test]
async fn published_key_verifies_the_access_token() {
    let app = app();
    let response = request_token(
        app.clone(),
        json!({"client_id":"feed","client_secret":"test-secret"}),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store");
    let issued = body(response).await;
    assert_eq!(issued["token_type"], "Bearer");
    let token = UntrustedToken::new(issued["access_token"].as_str().unwrap()).unwrap();

    let response = app
        .oneshot(Request::get("/auth/jwks").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let keys = body(response).await;
    let key = &keys["keys"][0];
    assert_eq!(key["kid"], token.header().key_id.as_deref().unwrap());
    assert_eq!(key["alg"], "EdDSA");
    assert_eq!(key["use"], "sig");
    assert_eq!(key["x"], key["kid"]);
    assert!(key.get("d").is_none());
    let jwk: JsonWebKey = serde_json::from_value(key.clone()).unwrap();
    let public = PublicKey::try_from(&jwk).unwrap();
    let verified: Token<Value> = Ed25519.validator(&public).validate(&token).unwrap();
    let claims = verified.claims();
    claims.validate_expiration(&TimeOptions::default()).unwrap();
    assert_eq!(claims.custom, json!({"sub":"feed"}));
    let lifetime = claims.expiration.unwrap() - claims.issued_at.unwrap();
    assert_eq!(lifetime.num_seconds(), 300);
    assert_eq!(issued["expires_in"], 300);
}

#[tokio::test]
async fn rejects_bad_credentials_without_identifying_the_wrong_field() {
    for (id, secret) in [("unknown", "test-secret"), ("feed", "wrong"), ("feed", "")] {
        let response = request_token(app(), json!({"client_id":id,"client_secret":secret})).await;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        assert_eq!(body(response).await, json!({"error":"invalid_client"}));
    }
    let missing = request_token(app(), json!({"client_id":"feed"})).await;
    assert_eq!(missing.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn checks_the_secret_for_the_requested_client() {
    let app = app();
    for (secret, status) in [
        ("posts-secret", StatusCode::OK),
        ("test-secret", StatusCode::UNAUTHORIZED),
    ] {
        let response = request_token(
            app.clone(),
            json!({"client_id":"posts","client_secret":secret}),
        )
        .await;
        assert_eq!(response.status(), status);
    }
}
