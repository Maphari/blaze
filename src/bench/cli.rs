use clap::Parser;

/// Benchmark command execution time.
#[derive(Parser, Debug, Clone)]
#[command(name = "bench", about = "Benchmark command execution")]
pub struct BenchArgs {
    /// Command to benchmark (use -- to separate)
    #[arg(required = true, trailing_var_arg = true)]
    pub command: Vec<String>,

    /// Number of iterations
    #[arg(short = 'c', long = "count", default_value = "10", value_name = "N")]
    pub count: usize,

    /// Number of warmup iterations (not counted)
    #[arg(short = 'w', long = "warmup", default_value = "2", value_name = "N")]
    pub warmup: usize,

    /// Output as JSON
    #[arg(long = "json")]
    pub json: bool,

    /// Output as CSV
    #[arg(long = "csv")]
    pub csv: bool,
}
