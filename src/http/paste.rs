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
        .await?;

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
) -> Result<(StatusCode, Json<Paste>), StatusCode> {
    match state.create_paste(payload, addr, Uuid::new_v4()).await {
        Ok(paste) => Ok((StatusCode::CREATED, Json(paste))),
        Err(_) => Err(StatusCode::BAD_REQUEST),
    }
}

#[axum_macros::debug_handler]
pub(crate) async fn create_paste_put(
    State(state): State<PasteRepository>,

    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    Path(title): Path<String>,
    content: String,
) -> Result<(StatusCode, Json<Paste>), StatusCode> {
    let mime_type = crate::http::mime::FILE_EXTENSION_MIME_TYPE.get(
        std::path::Path::new(&title).extension().and_then(|ext| ext.to_str()).unwrap_or("")
    ).unwrap_or(&"text/plain").to_string();

    let new_paste = CreatePaste {
        title,
        mime_type,
        content,
    };

    match state.create_paste(new_paste, addr, Uuid::new_v4()).await {
        Ok(paste) => Ok((StatusCode::CREATED, Json(paste))),
        Err(_) => Err(StatusCode::BAD_REQUEST),
    }
}

#[axum_macros::debug_handler]
pub(crate) async fn read_paste(
    State(state): State<PasteRepository>,
    Path(paste_id): Path<String>,
) -> Result<(StatusCode, Html<String>), StatusCode> {
    let id = Uuid::from_str(&paste_id)
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    let paste = state.read_paste(id).await
        .map_err(|e| match e {
            DatabaseError::NotFound => StatusCode::NOT_FOUND,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        })?;

    // WTF is this ugliness... TODO: make this API cleaner
    let lang = crate::http::prism::PrismLanguage::css_class(crate::http::prism::MIME_PRISM_LANGUAGE.get(&paste.mime_type).unwrap_or(&crate::http::prism::PrismLanguage::None)).await;

    let mut env = Environment::new();
    env.add_template("index", include_str!("templates/paste.html.jinja"))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let tmpl = env.get_template("index")
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let resp = tmpl.render(context!(
        assets => "http://127.0.0.1:8080",
        title => paste.title,
        content => paste.content,
        lang => lang,
    )).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok((StatusCode::OK, Html(resp)))
}

#[axum_macros::debug_handler]
pub(crate) async fn list_pastes(
    State(state): State<PasteRepository>,
) -> Result<(StatusCode, Json<Vec<Paste>>), StatusCode> {
    // TODO: pagination
    match state.list_pastes().await {
        Ok(pastes) => Ok((StatusCode::OK, Json(pastes))),
        Err(_) => Err(StatusCode::BAD_REQUEST),
    }
}

#[axum_macros::debug_handler]
pub(crate) async fn update_paste(
    State(state): State<PasteRepository>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    Path(paste_id): Path<String>,
    Json(payload): Json<UpdatePaste>,
) -> Result<(StatusCode, Json<Paste>), StatusCode> {
    let id = Uuid::from_str(&paste_id)
        .map_err(|_| StatusCode::BAD_REQUEST)?;

    match state.update_paste(id, payload, addr, Uuid::new_v4()).await {
        Ok(paste) => Ok((StatusCode::OK, Json(paste))),
        Err(_) => Err(StatusCode::BAD_REQUEST),
    }
}

#[axum_macros::debug_handler]
pub async fn delete_paste(
    State(state): State<PasteRepository>,
    Path(paste_id): Path<String>,
) -> Result<StatusCode, StatusCode> {
    let id = Uuid::from_str(&paste_id)
        .map_err(|_| StatusCode::BAD_REQUEST)?;

    match state.delete_paste(id).await {
        Ok(_) => Ok(StatusCode::NO_CONTENT),
        Err(DatabaseError::NotFound) => Err(StatusCode::NOT_FOUND),
        Err(_) => Err(StatusCode::BAD_REQUEST),
    }
}
