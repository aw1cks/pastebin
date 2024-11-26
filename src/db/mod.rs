pub(crate) mod error;
pub(crate) mod migrations;
pub(crate) mod paste;

use error::DatabaseConnectionError;
use sqlx::postgres::{PgPoolOptions, Postgres};
use std::env;

pub(crate) async fn connect() -> Result<sqlx::Pool<Postgres>, DatabaseConnectionError> {
    let connection_string = env::var("DATABASE_URL")
        .unwrap_or("postgres://postgres@localhost/pastebin".to_string());
    let max_pool_size = env::var("DATABASE_CONNECTION_POOL_SIZE")
        .unwrap_or("5".to_string())
        .parse::<u32>()?;

    let pool = PgPoolOptions::new()
        .max_connections(max_pool_size)
        .acquire_timeout(std::time::Duration::new(10, 0))
        .connect(&connection_string)
        .await?;

    migrations::MIGRATOR.run(&pool).await?;

    Ok(pool)
}
