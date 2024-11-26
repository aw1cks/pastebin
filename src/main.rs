pub(crate) mod db;
pub(crate) mod http;

#[tokio::main]
async fn main() {
    http::serve().await;
}
