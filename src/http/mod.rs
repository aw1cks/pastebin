pub(crate) mod error;
pub(crate) mod paste;

use axum::{
    http::StatusCode,
    Router,
    //routing::{get, post},
    routing::get,
};
use paste::PasteRepository;
use sqlx::postgres::PgPoolOptions;
use std::net::{Ipv4Addr, SocketAddr};
use tokio::net::TcpListener;

async fn root() -> (StatusCode, &'static str) {
    (StatusCode::NOT_FOUND, "404 not found\n")
}

pub async fn serve() {
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect("postgres://postgres@localhost/pastebin")
        .await.unwrap();
    let state = PasteRepository::new(pool);

    let app = Router::new()
        .route("/", get(root))
        .route("/:paste_id", get(paste::read_paste))
        .with_state(state)
    ;

    let addr = SocketAddr::from((Ipv4Addr::UNSPECIFIED, 8080));
    let listener = TcpListener::bind(addr).await.unwrap();

    axum::serve(listener, app).await.unwrap();
}
