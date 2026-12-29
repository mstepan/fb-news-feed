use axum::{Router, routing::get};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let app = Router::new().route("/health", get(|| async { "ok" }));
    let listener = TcpListener::bind("127.0.0.1:3000").await?;
    println!(
        "post-service listening on http://{}",
        listener.local_addr()?
    );
    axum::serve(listener, app).await
}
