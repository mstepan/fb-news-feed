use std::sync::Arc;

use axum::{
    Json, Router,
    extract::State,
    http::{StatusCode, header},
    response::IntoResponse,
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::application::{AuthApplicationService, ClientRepo, IssueError, JWT_TTL, TokenSigner};

pub fn routes<R: ClientRepo + 'static, S: TokenSigner + 'static>(
    auth: AuthApplicationService<R, S>,
) -> Router {
    Router::new()
        .route("/token", post(token::<R, S>))
        .route("/jwks", get(jwks::<R, S>))
        .with_state(Arc::new(auth))
}

async fn token<R: ClientRepo, S: TokenSigner>(
    State(auth): State<Arc<AuthApplicationService<R, S>>>,
    Json(input): Json<Credentials>,
) -> impl IntoResponse {
    let response = match auth.issue_token(&input.client_id, &input.client_secret) {
        Ok(access_token) => Json(TokenResponse {
            access_token,
            token_type: "Bearer",
            expires_in: JWT_TTL.num_seconds(),
        })
        .into_response(),
        Err(IssueError::InvalidClient) => (
            StatusCode::UNAUTHORIZED,
            Json(json!({"error":"invalid_client"})),
        )
            .into_response(),
        Err(IssueError::Signing(_)) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error":"server_error"})),
        )
            .into_response(),
    };
    ([(header::CACHE_CONTROL, "no-store")], response)
}

#[derive(Deserialize)]
struct Credentials {
    client_id: String,
    client_secret: String,
}

#[derive(Serialize)]
struct TokenResponse {
    access_token: String,
    token_type: &'static str,
    expires_in: i64,
}

async fn jwks<R: ClientRepo, S: TokenSigner>(
    State(auth): State<Arc<AuthApplicationService<R, S>>>,
) -> impl IntoResponse {
    let key = auth.verification_key();
    Json(JwksResponse {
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

#[derive(Serialize)]
struct JwksResponse<'a> {
    keys: [JsonWebKey<'a>; 1],
}

#[derive(Serialize)]
struct JsonWebKey<'a> {
    kty: &'static str,
    crv: &'static str,
    alg: &'static str,
    #[serde(rename = "use")]
    key_use: &'static str,
    kid: &'a str,
    x: &'a str,
}
