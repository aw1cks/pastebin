// TODO: healthcheck the DB connection
pub(crate) mod error;
pub(crate) mod migrations;
pub(crate) mod paste;

use crate::db::error::DatabaseConnectionError;

use ipnetwork::IpNetwork;
use sqlx::postgres::{PgPoolOptions, Postgres};
use std::net::SocketAddr;

pub(crate) async fn connect(
    connection_string: &str,
    pool_size: u32,
    timeout_sec: std::time::Duration,
) -> Result<sqlx::Pool<Postgres>, DatabaseConnectionError> {
    // TODO: review if this should be more configurable or any settings that we should add
    // e.g. max connection lifetime, idle timeout, etc.
    let pool = PgPoolOptions::new()
        .max_connections(pool_size)
        .acquire_timeout(timeout_sec)
        .connect(connection_string)
        .await?;

    migrations::MIGRATOR.run(&pool).await?;

    Ok(pool)
}

trait ToIpNetwork {
    fn to_ip_network(&self) -> IpNetwork;
}

impl ToIpNetwork for SocketAddr {
    fn to_ip_network(&self) -> IpNetwork {
        IpNetwork::from(self.ip())
    }
}
