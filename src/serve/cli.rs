//! CLI argument parsing for `blaze serve`.
//!
//! Defines [`ServeArgs`], a clap derive struct for the HTTP server CLI flags.

use clap::Parser;

/// Start an HTTP file server.
#[derive(Parser, Debug, Clone)]
#[command(name = "serve", about = "HTTP file server")]
pub struct ServeArgs {
    /// Port to listen on
    #[arg(
        short = 'p',
        long = "port",
        default_value = "8080",
        value_name = "PORT"
    )]
    pub port: u16,

    /// Host address to bind to
    #[arg(
        short = 'H',
        long = "host",
        default_value = "127.0.0.1",
        value_name = "HOST"
    )]
    pub host: String,

    /// Root directory to serve
    #[arg(short = 'd', long = "dir", default_value = ".", value_name = "DIR")]
    pub dir: String,

    /// Disable directory listing
    #[arg(long = "no-listing")]
    pub no_listing: bool,

    /// Don't follow symbolic links
    #[arg(long = "no-symlinks")]
    pub no_symlinks: bool,

    /// Enable CORS headers (Access-Control-Allow-Origin: *)
    #[arg(long = "cors")]
    pub cors: bool,

    /// Enable request logging to stderr
    #[arg(short = 'l', long = "log")]
    pub log: bool,

    /// Basic authentication (format: username:password)
    #[arg(short = 'a', long = "auth", value_name = "CREDENTIALS")]
    pub auth: Option<String>,

    /// Open browser on start
    #[arg(short = 'o', long = "open")]
    pub open: bool,

    /// Print the default config file path
    #[arg(long = "config-file")]
    pub config_file: bool,

    /// Print the config directory path
    #[arg(long = "config-dir")]
    pub config_dir: bool,
}
