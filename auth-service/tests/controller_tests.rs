use auth_service::{jwt, router};
use axum::{
    body,
    http::{self, header},
};

use serde_json::json;
use tower::ServiceExt as _;

enum MockAuth {
    Success,
    InvalidClient,
    SigningFailure,
    Jwks,
    NoCalls,
}

impl jwt::AuthService for MockAuth {
    fn issue_token(&self, id: &str, secret: &str) -> Result<String, jwt::IssueError> {
        assert_eq!((id, secret), ("feed", "test-secret"));
        match self {
            Self::Success => Ok("stub-token".into()),
            Self::InvalidClient => Err(jwt::IssueError::InvalidClient),
            Self::SigningFailure => Err(jwt::SigningError("private signing failure".into()).into()),
            _ => panic!("unexpected token request"),
        }
    }

    fn verification_key(&self) -> jwt::VerificationKey<'_> {
        assert!(matches!(self, Self::Jwks));
        jwt::VerificationKey {
            key_type: "OKP",
            curve: "Ed25519",
            algorithm: "EdDSA",
            id: "key-id",
            x: "public-key",
        }
    }
}

async fn request_token(
    app: axum::Router,
    credentials: impl Into<body::Body>,
) -> axum::response::Response {
    app.oneshot(
        http::Request::post("/auth/token")
            .header(header::CONTENT_TYPE, "application/json")
            .body(credentials.into())
            .unwrap(),
    )
    .await
    .unwrap()
}

async fn body(response: axum::response::Response) -> serde_json::Value {
    assert_eq!(response.headers()[header::CONTENT_TYPE], "application/json");
    let bytes = body::to_bytes(response.into_body(), 8192).await.unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

#[tokio::test]
async fn health_is_available_without_a_client() {
    let response = router(MockAuth::NoCalls)
        .oneshot(
            http::Request::get("/health")
                .body(body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), http::StatusCode::OK);
    assert_eq!(
        body::to_bytes(response.into_body(), 16).await.unwrap(),
        "ok"
    );
}

#[tokio::test]
async fn maps_credentials_and_service_results_to_token_responses() {
    for (auth, status, expected) in [
        (
            MockAuth::Success,
            http::StatusCode::OK,
            json!({
                "access_token":"stub-token", "token_type":"Bearer", "expires_in":300
            }),
        ),
        (
            MockAuth::InvalidClient,
            http::StatusCode::UNAUTHORIZED,
            json!({"error":"invalid_client"}),
        ),
        (
            MockAuth::SigningFailure,
            http::StatusCode::INTERNAL_SERVER_ERROR,
            json!({"error":"server_error"}),
        ),
    ] {
        let response = request_token(
            router(auth),
            r#"{"client_id":"feed","client_secret":"test-secret"}"#,
        )
        .await;
        assert_eq!(response.status(), status);
        assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store");
        assert_eq!(body(response).await, expected);
    }
}

#[tokio::test]
async fn rejects_invalid_json_before_calling_the_service() {
    for (input, status) in [
        ("{", http::StatusCode::BAD_REQUEST),
        (
            r#"{"client_id":"feed"}"#,
            http::StatusCode::UNPROCESSABLE_ENTITY,
        ),
        (
            r#"{"client_id":42,"client_secret":"test-secret"}"#,
            http::StatusCode::UNPROCESSABLE_ENTITY,
        ),
    ] {
        let response = request_token(router(MockAuth::NoCalls), input).await;
        assert_eq!(response.status(), status);
    }
}

#[tokio::test]
async fn serializes_the_public_key_as_a_jwk_set() {
    let response = router(MockAuth::Jwks)
        .oneshot(
            http::Request::get("/auth/jwks")
                .body(body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), http::StatusCode::OK);
    assert_eq!(
        body(response).await,
        json!({"keys":[{
            "kty":"OKP", "crv":"Ed25519", "alg":"EdDSA", "use":"sig", "kid":"key-id", "x":"public-key"
        }]})
    );
}
