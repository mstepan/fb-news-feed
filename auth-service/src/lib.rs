mod application;
mod controller;
mod domain;
mod persistence;

pub use domain::Client;
pub use persistence::{ConfigError, InMemoryClients};

pub fn router(clients: InMemoryClients) -> axum::Router {
    axum::Router::new()
        .route("/health", axum::routing::get(|| async { "ok" }))
        .nest("/v1", controller::routes(application::Auth::new(clients)))
}
