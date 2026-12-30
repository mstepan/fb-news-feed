pub mod jwt;

pub use jwt::{
    AuthApplicationService, Client, ConfigError, InMemoryClientRepo, TokenSigner, routes,
};

pub fn router<R: jwt::ClientRepo + 'static>(
    auth_app_service: jwt::AuthApplicationService<R>,
) -> axum::Router {
    axum::Router::new()
        .route("/health", axum::routing::get(|| async { "ok" }))
        .nest("/auth", jwt::routes(auth_app_service))
}
