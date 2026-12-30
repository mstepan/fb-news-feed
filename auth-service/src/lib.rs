pub mod jwt;

use axum::routing::{get, post};

pub fn router<S: jwt::AuthService + 'static>(auth: S) -> axum::Router {
    axum::Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/auth/token", post(jwt::token::<S>))
        .route("/auth/jwks", get(jwt::jwks::<S>))
        .with_state(std::sync::Arc::new(auth))
}
