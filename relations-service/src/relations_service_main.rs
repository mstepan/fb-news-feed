mod follower;
mod jwt;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let url = std::env::var("SCYLLADB_URL").unwrap_or_else(|_| "127.0.0.1:9042".into());
    let jwks =
        std::env::var("AUTH_JWKS_URL").unwrap_or_else(|_| "http://127.0.0.1:3002/auth/jwks".into());
    let app = follower::router(
        jwt::Verifier::new(jwks),
        follower::Store::connect(&url).await?,
    );
    let addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:3001".into());
    let listener = tokio::net::TcpListener::bind(addr).await?;
    println!(
        "relations-service listening on http://{}",
        listener.local_addr()?
    );
    axum::serve(listener, app).await?;
    Ok(())
}
