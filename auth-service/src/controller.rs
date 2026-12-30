use std::sync::Arc;

use axum::{
    Json, Router,
    extract::State,
    http::{StatusCode, header},
    response::IntoResponse,
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::application::{Auth, ClientRepo, IssueError, JWT_TTL};

pub fn routes<R: ClientRepo + 'static>(auth: Auth<R>) -> Router {
    Router::new()
        .route("/token", post(token::<R>))
        .route("/jwks", get(jwks::<R>))
        .with_state(Arc::new(auth))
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

async fn token<R: ClientRepo>(
    State(auth): State<Arc<Auth<R>>>,
    Json(input): Json<Credentials>,
) -> impl IntoResponse {
    let response = match auth.issue(&input.client_id, &input.client_secret) {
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

async fn jwks<R: ClientRepo>(State(auth): State<Arc<Auth<R>>>) -> Json<Value> {
    Json(json!({"keys": [{
        "kty": "OKP", "crv": "Ed25519", "alg": "EdDSA", "use": "sig",
        "kid": auth.public_key, "x": auth.public_key
    }]}))
}
