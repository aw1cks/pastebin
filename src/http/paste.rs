use crate::http::error::DatabaseError;

use axum::{
    extract::{
        ConnectInfo,
        Path,
        State
    },
    http::StatusCode,
    Json,
};
// use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use std::{net::{IpAddr, SocketAddr}, str::FromStr};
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

#[derive(Debug, Deserialize)]
pub(crate) struct CreatePaste {
    title: String,
    mime_type: String,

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

    pub(crate) async fn create_paste(&self, paste: CreatePaste, addr: SocketAddr, request_id: Uuid) -> Result<Paste, DatabaseError> {
        // TODO: timestamps
        let source_ip = match addr.ip() {
            IpAddr::V4(ip) => IpNetwork::new(ip.into(), 32).unwrap(),
            IpAddr::V6(ip) => IpNetwork::new(ip.into(), 128).unwrap(),
        };
        let result = Some(sqlx::query_as!(
            Paste,
            r#"
            INSERT INTO paste (title, mime_type, source_ip, request_id, content)
            VALUES($1, $2, $3, $4, $5)
            RETURNING paste_id, title, mime_type, source_ip, request_id, content
            "#,
            paste.title,
            paste.mime_type,
            source_ip,
            request_id,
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

#[axum_macros::debug_handler]
pub(crate) async fn create_paste_post(
    State(state): State<PasteRepository>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    Json(payload): Json<CreatePaste>,
) -> (StatusCode, Json<Paste>) {
    let paste = state.create_paste(payload, addr, Uuid::new_v4()).await.unwrap();

    (StatusCode::CREATED, Json(paste))
}

#[axum_macros::debug_handler]
pub(crate) async fn create_paste_put(
    State(state): State<PasteRepository>,

    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    Path(filename): Path<String>,
    content: String,
) -> (StatusCode, Json<Paste>) {
    let new_paste = CreatePaste {
        title: filename,
        mime_type: "text/x-python; charset=utf-8".to_owned(), // TODO: mime detection

        content,
    };
    let paste = state.create_paste(new_paste, addr, Uuid::new_v4()).await.unwrap();

    (StatusCode::CREATED, Json(paste))
}

#[axum_macros::debug_handler]
pub(crate) async fn read_paste(
    State(state): State<PasteRepository>,
    Path(paste_id): Path<String>,
) -> (StatusCode, Json<Paste>) {
    let id = Uuid::parse_str(&paste_id).unwrap();
    let paste = state.read_paste(id).await.unwrap();

    (StatusCode::OK, Json(paste))
}

#[axum_macros::debug_handler]
pub async fn delete_paste(
    State(state): State<PasteRepository>,
    Path(paste): Path<String>,
) -> StatusCode {
    let paste_id = Uuid::from_str(&paste).unwrap();
    state.delete_paste(paste_id).await.unwrap();

    StatusCode::NO_CONTENT
}
