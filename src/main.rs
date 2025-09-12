// TODO: integration testing
mod config;
mod db;
mod highlighting;
mod http;
mod state;

use clap::Parser;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

fn setup_tracing(verbosity: u8) {
    // Check if RUST_LOG is set and warn about potential conflicts
    if std::env::var("RUST_LOG").is_ok() {
        eprintln!("Warning: RUST_LOG environment variable is set but will be ignored. Use --verbosity/-v flags instead.");
    }

    let base_filter = match verbosity {
        0 => "warn",
        1 => "info", 
        2 => "debug",
        _ => "trace",
    };

    let filter_string = format!(
        "{},tower_http=debug,axum::rejection=trace,sqlx::postgres::notice=warn",
        base_filter
    );

    let env_filter = EnvFilter::new(filter_string);

    tracing_subscriber::registry()
        .with(env_filter)
        .with(tracing_subscriber::fmt::layer())
        .init();
}

#[tokio::main]
async fn main() {
    let cli = config::Cli::parse();
    setup_tracing(cli.verbosity);
    cli.validate().expect("Configuration validation failed");
    http::serve(cli).await;
}
