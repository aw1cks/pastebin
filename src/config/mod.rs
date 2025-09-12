// TODO: consider a different library for config parsing e.g. `config`, `figment`
// TODO: clear precedence between envvars and command line args
// TODO: documentation for each config option
// TODO: more thorough validation of config options
use bytesize::ByteSize;
use clap::Parser;
use std::net::SocketAddr;
use tracing::warn;

#[derive(Clone, Parser)]
#[command(version, about, long_about = None)]
pub(crate) struct Cli {
    /// Turn debugging information on
    #[arg(
        action=clap::ArgAction::Count,
        env="PASTEBIN_VERBOSITY",
        short,
        long,
    )]
    pub(crate) verbosity: u8,

    /// Database connection string - postgres DSN
    #[arg(
        env = "PASTEBIN_DB_CONNECTION_STRING",
        short = 'd',
        long,
        default_value = "postgres://postgres@localhost/pastebin",
    )]
    pub(crate) db_connection_string: String,

    /// Database connection timeout
    #[arg(
        value_parser=parse_duration,
        env="PASTEBIN_DB_CONNECTION_TIMEOUT_SEC",
        long,
        default_value="10"
    )]
    pub(crate) db_connection_timeout_sec: std::time::Duration,

    /// Database connection pool size
    #[arg(env = "PASTEBIN_DB_CONNECTION_POOL_SIZE", long, default_value = "5")]
    pub(crate) db_connection_pool_size: u32,

    /// Listen address to start HTTP server
    #[arg(
        env = "PASTEBIN_HTTP_LISTEN_ADDRESS",
        short = 'l',
        long,
        default_value = "127.0.0.1:8080"
    )]
    pub(crate) http_listen_address: SocketAddr,

    /// Maximum request body size - effectively limits the maximum size of a paste
    #[arg(
        env = "PASTEBIN_PASTE_MAX_SIZE_MB",
        long,
        default_value = "10",
    )]
    pub(crate) paste_max_size_mb: usize,
}

impl Cli {
    /// Validate configuration and emit warnings (call after tracing is set up)
    pub fn validate(&self) -> Result<(), String> {
        self.validate_paste_size()?;
        // Add other validations here as needed
        Ok(())
    }

    fn validate_paste_size(&self) -> Result<(), String> {
        const WARNING_THRESHOLD_MB: usize = 100;

        if self.paste_max_size_mb > WARNING_THRESHOLD_MB {
            let size_bytes = (self.paste_max_size_mb * 1024 * 1024) as u64;
            let human_readable = ByteSize(size_bytes);

            warn!(
                max_paste_size_mb = self.paste_max_size_mb,
                threshold_mb = WARNING_THRESHOLD_MB,
                "Maximum paste size {} exceeds recommended threshold",
                human_readable
            );
        }

        Ok(())
    }
}

fn parse_duration(arg: &str) -> Result<std::time::Duration, std::num::ParseIntError> {
    let seconds = arg.parse()?;
    Ok(std::time::Duration::from_secs(seconds))
}
