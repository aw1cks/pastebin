// TODO: integration testing
pub(crate) mod config;
pub(crate) mod db;
pub(crate) mod highlighting;
pub(crate) mod http;
pub(crate) mod state;

use clap::Parser;

#[tokio::main]
async fn main() {
    let cli = config::Cli::parse();
    http::serve(cli).await;
}
