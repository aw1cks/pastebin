pub(crate) mod mime;
pub(crate) mod paste;
pub(crate) mod shiki;
pub(crate) mod static_assets;

use crate::db::paste::PasteRepository;
use axum::{routing, Router};
use std::net::SocketAddr;
use tokio::net::TcpListener;

pub async fn serve(conf: crate::config::Cli) {
    let pool = crate::db::connect(conf.clone()).await.unwrap();
    let state = PasteRepository::new(pool);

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

    let listener = TcpListener::bind(conf.http_listen_addresss).await.unwrap();

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .unwrap();
}
