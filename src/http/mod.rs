pub(crate) mod mime;
pub(crate) mod paste;
pub(crate) mod prism;
pub(crate) mod static_assets;

use axum::{
    Router,
    routing,
};
use crate::db::paste::PasteRepository;
use std::net::{Ipv4Addr, SocketAddr};
use tokio::net::TcpListener;

pub async fn serve() {
    let pool = crate::db::connect().await.unwrap();
    let state = PasteRepository::new(pool);

    let app = Router::new()
        .route("/assets/*file", routing::get(static_assets::static_handler))
        .route("/paste", routing::get(paste::list_pastes).post(paste::create_paste_post))
        .route(
            "/paste/:paste",
            routing::put(paste::create_paste_put)
                .patch(paste::update_paste)
                .get(paste::read_paste)
                .delete(paste::delete_paste)
        )
        .with_state(state)
    ;

    let addr = SocketAddr::from((Ipv4Addr::UNSPECIFIED, 8080));
    let listener = TcpListener::bind(addr).await.unwrap();

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    ).await.unwrap();
}
