mod application;
mod controller;
mod domain;
mod persistence;

use application::Auth;
use persistence::InMemoryClients;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let clients = InMemoryClients::from_env()?;
    let app = controller::router(Auth::new(clients));
    let addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:3002".into());
    let listener = TcpListener::bind(addr).await?;
    println!(
        "auth-service listening on http://{}",
        listener.local_addr()?
    );
    axum::serve(listener, app).await
}
