//! CLI argument definitions via `clap` derive macros.

use clap::Parser;

/// Analyse a log file and surface errors, warnings, and a timeline.
#[derive(Parser, Debug)]
#[command(
    name    = "loganalyze",
    version,
    author,
    about   = "Analyse log files: counts, top errors, and an hourly timeline.",
    long_about = None,
)]
pub struct Cli {
    /// Path to the log file to analyse.
    #[arg(short, long, value_name = "FILE")]
    pub file: String,

    /// Only include entries at this level (ERROR, WARN, INFO, DEBUG, TRACE).
    #[arg(short = 'F', long, value_name = "LEVEL")]
    pub filter: Option<String>,

    /// Export the summary to a file.
    /// Supported extensions: .json, .csv
    #[arg(short, long, value_name = "PATH")]
    pub output: Option<String>,

    /// Number of top error patterns to show (default: 5).
    #[arg(long, default_value = "5", value_name = "N")]
    pub top: usize,

    /// Suppress the terminal summary (useful with --output).
    #[arg(short, long)]
    pub quiet: bool,
}
