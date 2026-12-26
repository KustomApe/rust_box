use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info,tower_http=info".into()))
        .init();

    let db_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite://shop.db".into());
    let addr = std::env::var("ADDR").unwrap_or_else(|_| "127.0.0.1:3000".into());

    let pool = ec_shop::init_db(&db_url).await?;
    let app = ec_shop::app(pool);

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!("🦀 Rusty Shop: http://{addr}");
    axum::serve(listener, app).await?;
    Ok(())
}
