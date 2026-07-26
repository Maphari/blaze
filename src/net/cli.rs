use clap::Parser;

/// Network diagnostic tools.
#[derive(Parser, Debug, Clone)]
#[command(name = "net", about = "Network diagnostic tools")]
pub struct NetArgs {
    #[command(subcommand)]
    pub command: Option<NetCommands>,
}

#[derive(clap::Subcommand, Debug, Clone)]
pub enum NetCommands {
    /// Scan open ports on a host
    Scan {
        /// Hostname or IP to scan
        host: String,
        /// Port range (e.g. 1-1000, 80,443, or comma-separated)
        #[arg(
            short = 'p',
            long = "ports",
            default_value = "1-1024",
            value_name = "RANGE"
        )]
        ports: String,
        /// Connection timeout in milliseconds
        #[arg(long = "timeout", default_value = "1000", value_name = "MS")]
        timeout: u64,
    },
    /// DNS lookup
    Dns {
        /// Hostname to resolve
        hostname: String,
        /// DNS server to query
        #[arg(short = 's', long = "server", value_name = "ADDR")]
        server: Option<String>,
    },
    /// HTTP ping — check if a URL is reachable
    Ping {
        /// URL to check (e.g. https://example.com)
        url: String,
        /// Timeout in seconds
        #[arg(long = "timeout", default_value = "5", value_name = "SECS")]
        timeout: u64,
    },
}
