mod jwt;

#[cfg(test)]
mod controller_tests;

use axum::routing::{get, post};

fn router<S: jwt::AuthService + 'static>(auth: S) -> axum::Router {
    axum::Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/auth/token", post(jwt::token::<S>))
        .route("/auth/jwks", get(jwt::jwks::<S>))
        .with_state(std::sync::Arc::new(auth))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client_repo = jwt::InMemoryClientRepo::from_env()?;
    let auth_service = jwt::AuthApplicationService::new(client_repo, jwt::TokenSigner::new());
    let routes = router(auth_service);
    let addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:3002".into());
    let listener = tokio::net::TcpListener::bind(addr).await?;
    println!(
        "auth-service listening on http://{}",
        listener.local_addr()?
    );
    axum::serve(listener, routes).await?;
    Ok(())
}
