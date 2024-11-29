use axum::{
    http::{header, StatusCode, Uri},
    response::{IntoResponse, Response},
};
use rust_embed::Embed;

#[derive(Embed)]
#[folder = "assets"]
#[include = "*.css"]
#[include = "vendor/*.js"]
#[include = "vendor/*.ttf"]
#[include = "theme/*.json"]
struct Assets;

pub(crate) struct StaticFile<T>(pub T);

impl<T> IntoResponse for StaticFile<T>
where
    T: Into<String>,
{
    fn into_response(self) -> Response {
        let path = self.0.into();

        match Assets::get(path.as_str()) {
            Some(content) => {
                let mime = crate::http::mime::from_filename(path, None);
                ([(header::CONTENT_TYPE, mime)], content.data).into_response()
            },
            None => (StatusCode::NOT_FOUND, "404 Not Found").into_response(),
        }
    }
}

pub(crate) async fn handler(uri: Uri) -> impl IntoResponse {
  let mut path = uri.path().trim_start_matches('/').to_string();

  if path.starts_with("assets/") {
    path = path.replace("assets/", "");
  }

  StaticFile(path)
}
