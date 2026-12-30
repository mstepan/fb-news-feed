use axum::{
    extract,
    http::{self, header},
    response::{self, IntoResponse as _},
    routing::{get, post},
};
use serde_json::json;
use std::sync;

use crate::jwt::application::{AuthService, IssueError, JWT_TTL};

pub fn routes<S: AuthService + 'static>(auth: S) -> axum::Router {
    axum::Router::new()
        .route("/token", post(token::<S>))
        .route("/jwks", get(jwks::<S>))
        .with_state(sync::Arc::new(auth))
}

async fn token<S: AuthService>(
    extract::State(auth): extract::State<sync::Arc<S>>,
    axum::Json(input): axum::Json<Credentials>,
) -> impl response::IntoResponse {
    let response = match auth.issue_token(&input.client_id, &input.client_secret) {
        Ok(access_token) => axum::Json(TokenResponse {
            access_token,
            token_type: "Bearer",
            expires_in: JWT_TTL.num_seconds(),
        })
        .into_response(),
        Err(IssueError::InvalidClient) => (
            http::StatusCode::UNAUTHORIZED,
            axum::Json(json!({"error":"invalid_client"})),
        )
            .into_response(),
        Err(IssueError::Signing(_)) => (
            http::StatusCode::INTERNAL_SERVER_ERROR,
            axum::Json(json!({"error":"server_error"})),
        )
            .into_response(),
    };
    ([(header::CACHE_CONTROL, "no-store")], response)
}

#[derive(serde::Deserialize)]
struct Credentials {
    client_id: String,
    client_secret: String,
}

#[derive(serde::Serialize)]
struct TokenResponse {
    access_token: String,
    token_type: &'static str,
    expires_in: i64,
}

async fn jwks<S: AuthService>(
    extract::State(auth): extract::State<sync::Arc<S>>,
) -> impl response::IntoResponse {
    let key = auth.verification_key();
    axum::Json(JwksResponse {
        keys: [JsonWebKey {
            kty: key.key_type,
            crv: key.curve,
            alg: key.algorithm,
            key_use: "sig",
            kid: key.id,
            x: key.x,
        }],
    })
    .into_response()
}

#[derive(serde::Serialize)]
struct JwksResponse<'a> {
    keys: [JsonWebKey<'a>; 1],
}

#[derive(serde::Serialize)]
struct JsonWebKey<'a> {
    kty: &'static str,
    crv: &'static str,
    alg: &'static str,
    #[serde(rename = "use")]
    key_use: &'static str,
    kid: &'a str,
    x: &'a str,
}
