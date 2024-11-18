pub(crate) mod error;
pub(crate) mod mime;
pub(crate) mod paste;
pub(crate) mod prism;

use axum::{
    http::StatusCode,
    Router,
    routing::{delete, get, get_service, patch, post, put},
};
use paste::PasteRepository;
use sqlx::postgres::PgPoolOptions;
use std::env;
use std::net::{Ipv4Addr, SocketAddr};
use tokio::net::TcpListener;
use tower_http::services::ServeDir;

async fn root() -> (StatusCode, &'static str) {
    (StatusCode::NOT_FOUND, "404 not found\n")
}

pub async fn serve() {
    let pg_conn_string = env::var("DATABASE_URL")
        .unwrap_or("postgres://postgres@localhost/pastebin".to_string());
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&pg_conn_string)
        .await.unwrap();
    let state = PasteRepository::new(pool);

    let app = Router::new()
        .route("/", get(root))
        .route("/paste", get(paste::list_pastes).post(paste::create_paste_post))
        .route(
            "/paste/:paste", 
            put(paste::create_paste_put)
                .patch(paste::update_paste)
                .get(paste::read_paste)
                .delete(paste::delete_paste)
        )
        .with_state(state)
        .fallback(get_service(ServeDir::new("./assets")))
    ;

    let addr = SocketAddr::from((Ipv4Addr::UNSPECIFIED, 8080));
    let listener = TcpListener::bind(addr).await.unwrap();

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    ).await.unwrap();
}
