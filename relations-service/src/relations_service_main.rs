use axum::{Router, routing::get};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let app = Router::new().route("/health", get(|| async { "ok" }));
    let listener = TcpListener::bind("127.0.0.1:3001").await?;
    println!(
        "relations-service listening on http://{}",
        listener.local_addr()?
    );
    axum::serve(listener, app).await
}
