pub mod jwt;

pub fn router(auth_app_service: impl jwt::AuthService + 'static) -> axum::Router {
    axum::Router::new()
        .route("/health", axum::routing::get(|| async { "ok" }))
        .nest("/auth", jwt::routes(auth_app_service))
}
