mod domain;
mod application;
mod infrastructure;

use infrastructure::config::database::establish_connection;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive(tracing::Level::INFO.into())
        )
        .init();

    // Establish database connection
    let _db = establish_connection().await?;
    tracing::info!("Database connection established");

    Ok(())
}
