use std::sync::Arc;

use axum::{
    Json, Router,
    extract::State,
    http::{StatusCode, header},
    response::IntoResponse,
    routing::{get, post},
};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::application::{Auth, IssueError, LIFETIME};

pub fn router(auth: Auth) -> Router {
    Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/v1/token", post(token))
        .route("/v1/jwks", get(jwks))
        .with_state(Arc::new(auth))
}

#[derive(Deserialize)]
struct Credentials {
    client_id: String,
    client_secret: String,
}

async fn token(State(auth): State<Arc<Auth>>, Json(input): Json<Credentials>) -> impl IntoResponse {
    let (status, body) = match auth.issue(&input.client_id, &input.client_secret) {
        Ok(token) => (
            StatusCode::OK,
            json!({
                "access_token": token, "token_type": "Bearer", "expires_in": LIFETIME.num_seconds()
            }),
        ),
        Err(IssueError::InvalidClient) => {
            (StatusCode::UNAUTHORIZED, json!({"error":"invalid_client"}))
        }
        Err(IssueError::Signing) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            json!({"error":"server_error"}),
        ),
    };
    (status, [(header::CACHE_CONTROL, "no-store")], Json(body))
}

async fn jwks(State(auth): State<Arc<Auth>>) -> Json<Value> {
    Json(json!({"keys": [{
        "kty": "OKP", "crv": "Ed25519", "alg": "EdDSA", "use": "sig",
        "kid": auth.public_key, "x": auth.public_key
    }]}))
}

#[cfg(test)]
mod tests;
