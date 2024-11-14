use crate::http::error::DatabaseError;

use axum::{
    extract::{
        ConnectInfo,
        Path,
        State
    },
    http::StatusCode,
    Json,
    response::Html,
};
// use chrono::NaiveDateTime;
use minijinja::{Environment, context};
use serde::{Deserialize, Serialize};
use std::{net::{IpAddr, SocketAddr}, str::FromStr};
use sqlx::{FromRow, PgPool};
use ipnetwork::IpNetwork;
use uuid::Uuid;

#[derive(Debug, FromRow, Deserialize, Serialize)]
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
    title: Option<String>,
    mime_type: Option<String>,

    content: Option<String>,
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

    pub(crate) async fn update_paste(&self, id: Uuid, paste: UpdatePaste, addr: SocketAddr, request_id: Uuid) -> Result<Paste, DatabaseError> {
        // TODO: timestamps
        let source_ip = match addr.ip() {
            IpAddr::V4(ip) => IpNetwork::new(ip.into(), 32).unwrap(),
            IpAddr::V6(ip) => IpNetwork::new(ip.into(), 128).unwrap(),
        };

        let mut query_builder = sqlx::QueryBuilder::new("UPDATE paste SET");
        let mut fields_updated = 0;
        if let Some(title) = paste.title {
            query_builder.push(" title = ");
            query_builder.push_bind(title);
            query_builder.push(",");
            fields_updated += 1;
        }
        if let Some(mime_type) = paste.mime_type {
            query_builder.push(" mime_type = ");
            query_builder.push_bind(mime_type);
            query_builder.push(",");
            fields_updated += 1;
        }
        if let Some(content) = paste.content {
            query_builder.push(" content = ");
            query_builder.push_bind(content);
            query_builder.push(",");
            fields_updated += 1;
        }
        if fields_updated == 0 {
            return Err(DatabaseError::NullUpdate);
        }

        query_builder.push(" source_ip = ");
        query_builder.push_bind(source_ip);
            query_builder.push(",");
        query_builder.push(" request_id = ");
        query_builder.push_bind(request_id);


        query_builder.push(" WHERE paste_id = ");
        query_builder.push_bind(id);
        query_builder.push(" RETURNING paste_id, title, mime_type, source_ip, request_id, content");

        let result = query_builder.build_query_as::<Paste>()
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
    Path(title): Path<String>,
    content: String,
) -> (StatusCode, Json<Paste>) {
    let file_extension = std::path::Path::new(&title).extension().and_then(|ext| ext.to_str()).unwrap_or("");
    let mime_type = crate::http::mime::FILE_EXTENSION_MIME_TYPE.get(&file_extension).unwrap_or(&"text/plain").to_string();

    let new_paste = CreatePaste {
        title,
        mime_type,

        content,
    };
    let paste = state.create_paste(new_paste, addr, Uuid::new_v4()).await.unwrap();

    (StatusCode::CREATED, Json(paste))
}

#[axum_macros::debug_handler]
pub(crate) async fn read_paste(
    State(state): State<PasteRepository>,
    Path(paste_id): Path<String>,
) -> (StatusCode, Html<String>) {
    let id = Uuid::parse_str(&paste_id).unwrap();
    let paste = state.read_paste(id).await.unwrap();

    // WTF is this ugliness... TODO: make this API cleaner
    let lang = crate::http::prism::PrismLanguage::css_class(crate::http::prism::MIME_PRISM_LANGUAGE.get(&paste.mime_type).unwrap()).await;

    let mut env = Environment::new();
    env.add_template("index", include_str!("templates/paste.html.jinja")).unwrap();
    let tmpl = env.get_template("index").unwrap();

    let resp = tmpl.render(context!(
        assets => "http://127.0.0.1:8080",
        title => paste.title,
        content => paste.content,
        lang => lang,
    )).unwrap();

    (StatusCode::OK, Html(resp))
}

#[axum_macros::debug_handler]
pub(crate) async fn update_paste(
    State(state): State<PasteRepository>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    Path(paste_id): Path<String>,
    Json(payload): Json<UpdatePaste>,
) -> (StatusCode, Json<Paste>) {
    let id = Uuid::parse_str(&paste_id).unwrap();
    let paste = state.update_paste(id, payload, addr, Uuid::new_v4()).await.unwrap();

    (StatusCode::NO_CONTENT, Json(paste))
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
