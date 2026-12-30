mod follower;
mod jwt;
mod store;
mod user;

use axum::{
    Router,
    http::StatusCode,
    routing::{get, post, put},
};
use std::sync::Arc;

type DbError = Box<dyn std::error::Error + Send + Sync>;

fn database_error(err: DbError) -> StatusCode {
    eprintln!("database operation failed: {err}");
    StatusCode::SERVICE_UNAVAILABLE
}

trait Repository: follower::RelationshipStore + user::UserStore {}
impl<T: follower::RelationshipStore + user::UserStore> Repository for T {}

struct App {
    verifier: Box<dyn jwt::Identity>,
    store: Box<dyn Repository>,
}

fn router(verifier: impl jwt::Identity + 'static, store: impl Repository + 'static) -> Router {
    Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/users", post(user::create))
        .route(
            "/users/{user_to_follow_id}/follow",
            put(follower::follow).delete(follower::unfollow),
        )
        .with_state(Arc::new(App {
            verifier: Box::new(verifier),
            store: Box::new(store),
        }))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let url = std::env::var("SCYLLADB_URL").unwrap_or_else(|_| "127.0.0.1:9042".into());
    let jwks =
        std::env::var("AUTH_JWKS_URL").unwrap_or_else(|_| "http://127.0.0.1:3002/auth/jwks".into());
    let app = router(jwt::Verifier::new(jwks), store::Store::connect(&url).await?);
    let addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:3001".into());
    let listener = tokio::net::TcpListener::bind(addr).await?;
    println!(
        "relations-service listening on http://{}",
        listener.local_addr()?
    );
    axum::serve(listener, app).await?;
    Ok(())
}

#[cfg(test)]
mod router_test;
