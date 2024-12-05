use crate::db::error::PasteError;
use crate::db::paste::{Paste, PasteRepository};

use axum::{
    extract::{
        ConnectInfo,
        Path,
        Query,
        State,
    },
    http::StatusCode,
    response::{
        Html,
        IntoResponse,
        Json,
        Response,
    },
};
// use chrono::NaiveDateTime;
use minijinja::{Environment, context};
use serde::Deserialize;
use std::net::SocketAddr;
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub(crate) struct CreatePaste {
    pub(crate) title: String,
    pub(crate) mime_type: Option<String>,

    pub(crate) content: String,
}

#[derive(Deserialize)]
pub(crate) struct UpdatePaste {
    pub(crate) title: Option<String>,
    pub(crate) mime_type: Option<String>,

    pub(crate) content: Option<String>,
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
    let mime_type = crate::http::mime::from_filename(title.clone(), None);
    let new_paste = CreatePaste {
        title,
        mime_type: Some(mime_type),
        content,
    };

    match state.create_paste(new_paste, addr, Uuid::new_v4()).await {
        Ok(paste) => Ok((StatusCode::CREATED, Json(paste))),
        Err(_) => Err(StatusCode::BAD_REQUEST),
    }
}

#[derive(Deserialize)]
pub(crate) struct ReadPasteUrlParams {
    raw: Option<bool>,
    lang: Option<String>,
}

#[axum_macros::debug_handler]
pub(crate) async fn read_paste(
    State(state): State<PasteRepository>,
    params: Query<ReadPasteUrlParams>,
    Path(paste_id): Path<Uuid>,
) -> Result<(StatusCode, Response), StatusCode> {
    let paste = state.read_paste(paste_id).await
        .map_err(|e| match e {
            PasteError::NotFound => StatusCode::NOT_FOUND,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        })?;

    if params.raw.unwrap_or(false) {
        return Ok((StatusCode::OK, paste.content.into_response()));
    }

    let lang = crate::http::shiki::get_lang(paste.mime_type, params.lang.clone()).await;

    let mut env = Environment::new();
    env.add_template("index", include_str!("templates/paste.html.jinja"))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let tmpl = env.get_template("index")
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let resp = tmpl.render(context!(
        //assets => "http://127.0.0.1:8080",
        assets => "../assets",
        title => paste.title,
        content => paste.content,
        lang => lang,
        theme => "../assets/theme/oxocarbon-5-dark.json",
    )).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok((StatusCode::OK, Html(resp).into_response()))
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
    Path(paste_id): Path<Uuid>,
    Json(payload): Json<UpdatePaste>,
) -> Result<(StatusCode, Json<Paste>), StatusCode> {
    match state.update_paste(paste_id, payload, addr, Uuid::new_v4()).await {
        Ok(paste) => Ok((StatusCode::OK, Json(paste))),
        Err(_) => Err(StatusCode::BAD_REQUEST),
    }
}

#[axum_macros::debug_handler]
pub async fn delete_paste(
    State(state): State<PasteRepository>,
    Path(paste_id): Path<Uuid>,
) -> Result<StatusCode, StatusCode> {
    match state.delete_paste(paste_id).await {
        Ok(_) => Ok(StatusCode::NO_CONTENT),
        Err(PasteError::NotFound) => Err(StatusCode::NOT_FOUND),
        Err(_) => Err(StatusCode::BAD_REQUEST),
    }
}
