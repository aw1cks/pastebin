use crate::http::error::DatabaseError;

use axum::{Json, http::StatusCode, extract::{Path, State}};
// use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use ipnetwork::IpNetwork;
use uuid::Uuid;

#[derive(Debug, Deserialize, Serialize)]
pub(crate) struct Paste {
    paste_id: Uuid,

    title: String,
    mime_type: String,
    source_ip: IpNetwork,
    request_id: Uuid,

    // created_at: NaiveDateTime,
    // updated_at: NaiveDateTime,

    content: String,
}

#[derive(Deserialize)]
pub(crate) struct CreatePaste {
    title: String,
    mime_type: String,
    source_ip: IpNetwork,
    request_id: Uuid,

    content: String,
}

#[derive(Deserialize)]
pub(crate) struct UpdatePaste {
    paste_id: Uuid,

    title: String,
    mime_type: String,
    source_ip: IpNetwork,
    request_id: Uuid,

    content: String,
}

#[derive(Clone)]
pub(crate) struct PasteRepository {
    pool: PgPool,
}

impl PasteRepository {
    pub(crate) fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub(crate) async fn create_paste(&self, paste: CreatePaste) -> Result<Paste, DatabaseError> {
        // TODO: timestamps
        let result = Some(sqlx::query_as!(
            Paste,
            r#"
            INSERT INTO paste (title, mime_type, source_ip, request_id, content)
            VALUES($1, $2, $3, $4, $5)
            RETURNING paste_id, title, mime_type, source_ip, request_id, content
            "#,
            paste.title,
            paste.mime_type,
            paste.source_ip,
            paste.request_id,
            paste.content
        )
        .fetch_one(&self.pool)
        .await?);

        result.ok_or(DatabaseError::NotFound)
    }

    pub(crate) async fn read_paste(&self, paste: Uuid) -> Result<Paste, DatabaseError> {
        let result = sqlx::query_as!(
            Paste,
            r#"
            SELECT
                paste_id,
                title,
                mime_type,
                source_ip,
                request_id,
                content
            FROM paste
            WHERE paste_id = $1
            "#,
            paste
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(result)
    }

    pub(crate) async fn list_pastes(&self) -> Result<Vec<Paste>, DatabaseError> {
        let results = sqlx::query_as!(
            Paste,
            r#"
            SELECT
                paste_id,
                title,
                mime_type,
                source_ip,
                request_id,
                content
            FROM paste
            ORDER BY pk;
            "#
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(results)
    }

    pub(crate) async fn update_paste(&self, paste: UpdatePaste) -> Result<Paste, DatabaseError> {
        // TODO:
        //  - timestamps
        //  - allow updating subset of fields
        let result = sqlx::query_as!(
            Paste,
            r#"
            UPDATE paste
            SET
                title = $2,
                mime_type = $3,
                source_ip = $4,
                request_id = $5,
                content = $6
            WHERE
                paste_id = $1
            RETURNING paste_id, title, mime_type, source_ip, request_id, content
            "#,
            paste.paste_id,
            paste.title,
            paste.mime_type,
            paste.source_ip,
            paste.request_id,
            paste.content,
        )
        .fetch_one(&self.pool)
        .await.unwrap();

        Ok(result)
    }

    pub(crate) async fn delete_paste(&self, paste: Uuid) -> Result<(), DatabaseError> {
        let result = sqlx::query!(
            r#"
            DELETE FROM paste
            WHERE paste_id = $1
            "#,
            paste
        )
        .execute(&self.pool)
        .await?;

        if result.rows_affected() == 0 {
            return Err(DatabaseError::NotFound);
        }

        Ok(())
    }
}

pub async fn read_paste(
    Path(paste_id): Path<String>,
    State(state): State<PasteRepository>,
) -> (StatusCode, Json<Paste>) {
    let id = Uuid::parse_str(&paste_id).unwrap();
    let paste = state.read_paste(id).await.unwrap();

    (StatusCode::OK, Json(paste))
}
