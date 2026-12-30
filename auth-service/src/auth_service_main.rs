use auth_service::{AuthApplicationService, InMemoryClientRepo, TokenSignerImpl, router};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client_repo = InMemoryClientRepo::from_env()?;
    let auth_service = AuthApplicationService::new(client_repo, TokenSignerImpl::generate());
    let routes = router(auth_service);
    let addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:3002".into());
    let listener = TcpListener::bind(addr).await?;
    println!(
        "auth-service listening on http://{}",
        listener.local_addr()?
    );
    axum::serve(listener, routes).await?;
    Ok(())
}
