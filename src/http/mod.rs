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
use axum::extract::{ConnectInfo, FromRequestParts};
use axum::http::{request::Parts, StatusCode};
use axum::{routing, Router};
use std::net::SocketAddr;
use tokio::net::TcpListener;
use tower::ServiceBuilder;
use tower_http::{
    timeout::TimeoutLayer,
    trace::{DefaultOnRequest, DefaultOnResponse, TraceLayer},
    ServiceBuilderExt,
};
use tracing::Level;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Debug, Clone)]
pub(crate) struct RequestId(pub(crate) uuid::Uuid);
impl RequestId {
    pub fn new() -> Self {
        Self(uuid::Uuid::new_v4())
    }

    pub fn as_uuid(&self) -> uuid::Uuid {
        self.0
    }
}

impl std::fmt::Display for RequestId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl<S> FromRequestParts<S> for RequestId
where
    S: Send + Sync,
{
    type Rejection = (StatusCode, &'static str);

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        parts
            .extensions
            .get::<RequestId>()
            .cloned()
            .ok_or((StatusCode::INTERNAL_SERVER_ERROR, "Request ID not found"))
    }
}

async fn request_id_middleware(
    mut request: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    let request_id = RequestId::new();

    let source_ip = request
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|connect_info| connect_info.0.ip())
        .unwrap_or_else(|| std::net::IpAddr::V4(std::net::Ipv4Addr::UNSPECIFIED));

    request.extensions_mut().insert(request_id);
    request.extensions_mut().insert(source_ip);

    next.run(request).await
}

pub async fn serve(conf: crate::config::Cli) {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| {
                "info,tower_http=debug,axum::rejection=trace,sqlx::postgres::notice=warn".into()
            }),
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
                .layer(axum::middleware::from_fn(request_id_middleware))
                // Add high level tracing/logging to all requests
                .layer(
                    TraceLayer::new_for_http()
                        .make_span_with(|request: &axum::extract::Request<axum::body::Body>| {
                            let request_id = request
                                .extensions()
                                .get::<RequestId>()
                                .map(|id| id.to_string())
                                .unwrap_or_else(|| "unknown".to_string());

                            let source_ip = request
                                .extensions()
                                .get::<std::net::IpAddr>()
                                .map(|ip| ip.to_string())
                                .unwrap_or_else(|| "unknown".to_string());

                            tracing::span!(
                                Level::INFO,
                                "request",
                                source_ip = tracing::field::display(source_ip),
                                method = tracing::field::display(request.method()),
                                uri = tracing::field::display(request.uri()),
                                version = tracing::field::debug(request.version()),
                                request_id = tracing::field::display(request_id)
                            )
                        })
                        .on_request(DefaultOnRequest::new().level(Level::INFO))
                        .on_response(DefaultOnResponse::new().level(Level::INFO)),
                )
                // Add timeout
                .layer(TimeoutLayer::new(std::time::Duration::from_secs(30)))
                // Add compression
                .compression(),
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
