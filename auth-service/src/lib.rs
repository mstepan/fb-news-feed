mod auth_controller;
mod jwt;

use jwt::application::ClientRepo;
pub use jwt::application::{AuthApplicationService, Client};
pub use jwt::{ConfigError, InMemoryClientRepo, TokenSigner};

pub fn router<R: ClientRepo + 'static>(
    auth_app_service: AuthApplicationService<R>,
) -> axum::Router {
    axum::Router::new()
        .route("/health", axum::routing::get(|| async { "ok" }))
        .nest("/auth", auth_controller::routes(auth_app_service))
}
