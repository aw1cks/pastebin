use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum DatabaseConnectionError {
    #[error("Cannot load configuration: {0}")]
    ConfigurationInvalidInt(#[from] std::num::ParseIntError),

    #[error("Cannot connect to database: {0}")]
    Sqlx(#[from] sqlx::Error),

    #[error("Cannot run database migrations: {0}")]
    MigrationFailure(#[from] sqlx::migrate::MigrateError),
}

#[derive(Debug, Error)]
pub(crate) enum PasteError {
    #[error("Entry not found")]
    NotFound,

    #[error("No fields to update")]
    NullUpdate,

    #[error("Error in database: {0}")]
    Sqlx(#[from] sqlx::Error),

    #[error("Error parsing IP address: {0}")]
    Ipnetwork(#[from] ipnetwork::IpNetworkError),
}
