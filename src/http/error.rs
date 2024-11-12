use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum DatabaseError {
    #[error("Error accessing database: {0}")]
    DatabaseError(#[from] sqlx::Error),

    #[error("Entry not found")]
    NotFound,

    #[error("No fields to update")]
    NullUpdate,
}
