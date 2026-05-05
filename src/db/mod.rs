use sqlx::PgPool;

use crate::config::Config;

pub mod postgres;

pub async fn start_db_connections(config: &Config) -> Result<PgPool, anyhow::Error> {
    tracing::info!("Connecting to {}", config.database_url);
    let pg_pool = sqlx::PgPool::connect(&config.database_url).await?;
    tracing::info!("Connected to Postgres");

    sqlx::migrate!("./migrations").run(&pg_pool).await?;
    tracing::info!("Migrations applied");

    Ok(pg_pool)
}
