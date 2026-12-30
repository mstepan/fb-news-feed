mod application;
mod controller;
mod domain;
mod persistence;

pub use domain::Client;
pub use persistence::{ConfigError, InMemoryClientRepo};

pub fn router(clients: InMemoryClientRepo) -> axum::Router {
    axum::Router::new()
        .route("/health", axum::routing::get(|| async { "ok" }))
        .nest("/auth", controller::routes(application::Auth::new(clients)))
}
