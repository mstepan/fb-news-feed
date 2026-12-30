mod application;
mod auth_controller;
mod jwt;
mod persistence;

pub use application::{AuthApplicationService, Client};
use application::{ClientRepo, TokenSigner};
pub use jwt::TokenSignerImpl;
pub use persistence::{ConfigError, InMemoryClientRepo};

pub fn router<R: ClientRepo + 'static, S: TokenSigner + 'static>(
    auth_app_service: AuthApplicationService<R, S>,
) -> axum::Router {
    axum::Router::new()
        .route("/health", axum::routing::get(|| async { "ok" }))
        .nest("/auth", auth_controller::routes(auth_app_service))
}
