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
use tower::ServiceBuilder;
use tower_http::{
    trace::{DefaultMakeSpan, DefaultOnRequest, DefaultOnResponse, TraceLayer},
    timeout::TimeoutLayer,
    ServiceBuilderExt,
};
use tracing::{Level};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

pub async fn serve(conf: crate::config::Cli) {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,tower_http=debug,axum::rejection=trace,sqlx::postgres::notice=warn".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let pool = crate::db::connect(conf.clone())
        .await
        .expect("Postgres conection failed");
    let state = PasteRepository::new(pool).expect("Failed to create paste repository");

    let app = Router::new()
        .route("/assets/{*file}", routing::get(static_assets::handler))
        .route(
            "/paste",
            routing::get(paste::list_pastes).post(paste::create_paste_post),
        )
        .route(
            "/paste/{paste}",
            routing::put(paste::create_paste_put)
                .patch(paste::update_paste)
                .get(paste::read_paste)
                .delete(paste::delete_paste),
        )
        .with_state(state)
        .layer(
            ServiceBuilder::new()
                // Add high level tracing/logging to all requests
                .layer(
                    TraceLayer::new_for_http()
                        .make_span_with(DefaultMakeSpan::new().level(Level::INFO))
                        .on_request(DefaultOnRequest::new().level(Level::INFO))
                        .on_response(DefaultOnResponse::new().level(Level::INFO))
                )
                // Add timeout
                .layer(TimeoutLayer::new(std::time::Duration::from_secs(30)))
                // Add compression
                .compression()
        );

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
