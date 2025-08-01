//TODO: Move all HTML templating logic to its own crate
//TODO: add logging middleware
//TODO: input sanitization
//TODO: add timeouts (server timeout & handle slowloris too)
//TODO: add OTel tracing
//TODO: add metrics, healthz, livez, readyz endpoints
//TODO: auth strategy. Some of these endpoints e.g. PATCH, DELETE should definitely be protected.
// Maybe adjust rate limits for authenticated users?
// TODO: API versioning strategy. Maybe use a prefix like /v1/ ?
// TODO: OpenAPI spec generation. Maybe embed a swagger UI or similar
pub(crate) mod inkjet;
pub(crate) mod mime;
pub(crate) mod paste;
pub(crate) mod static_assets;

use crate::db::paste::PasteRepository;
use axum::{routing, Router};
use std::net::SocketAddr;
use tokio::net::TcpListener;

pub async fn serve(conf: crate::config::Cli) {
    let pool = crate::db::connect(conf.clone())
        .await
        .expect("Postgres conection failed");
    let state = PasteRepository::new(pool).expect("Failed to create paste repository");

    let app = Router::new()
        .route("/assets/*file", routing::get(static_assets::handler))
        .route(
            "/paste",
            routing::get(paste::list_pastes).post(paste::create_paste_post),
        )
        .route(
            "/paste/:paste",
            routing::put(paste::create_paste_put)
                .patch(paste::update_paste)
                .get(paste::read_paste)
                .delete(paste::delete_paste),
        )
        .with_state(state);

    let listener = TcpListener::bind(conf.http_listen_address)
        .await
        .expect("Failed to bind to listen address");

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .expect("Failed to start webserver")
}
