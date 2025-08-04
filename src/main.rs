// TODO: integration testing
mod config;
mod db;
mod highlighting;
mod http;
mod state;

use clap::Parser;

#[tokio::main]
async fn main() {
    let cli = config::Cli::parse();
    http::serve(cli).await;
}
