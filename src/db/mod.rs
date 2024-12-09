pub(crate) mod error;
pub(crate) mod migrations;
pub(crate) mod paste;

use error::DatabaseConnectionError;
use sqlx::postgres::{PgPoolOptions, Postgres};

pub(crate) async fn connect(
    conf: crate::config::Cli,
) -> Result<sqlx::Pool<Postgres>, DatabaseConnectionError> {
    let pool = PgPoolOptions::new()
        .max_connections(conf.db_connection_pool_size)
        .acquire_timeout(conf.db_connection_timeout_sec)
        .connect(&conf.db_connection_string)
        .await?;

    migrations::MIGRATOR.run(&pool).await?;

    Ok(pool)
}
