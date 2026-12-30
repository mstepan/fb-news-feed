mod application;
mod auth_controller;
mod jwt;
mod persistence;

use application::ClientRepo;
pub use application::{AuthApplicationService, Client};
pub use jwt::TokenSigner;
pub use persistence::{ConfigError, InMemoryClientRepo};

pub fn router<R: ClientRepo + 'static>(
    auth_app_service: AuthApplicationService<R>,
) -> axum::Router {
    axum::Router::new()
        .route("/health", axum::routing::get(|| async { "ok" }))
        .nest("/auth", auth_controller::routes(auth_app_service))
}
