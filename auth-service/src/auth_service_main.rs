use auth_service::{InMemoryClientRepo, router};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let clients = InMemoryClientRepo::from_env()?;
    let app = router(clients);
    let addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:3002".into());
    let listener = TcpListener::bind(addr).await?;
    println!(
        "auth-service listening on http://{}",
        listener.local_addr()?
    );
    axum::serve(listener, app).await?;
    Ok(())
}
