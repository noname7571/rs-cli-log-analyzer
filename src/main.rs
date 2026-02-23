//! Entry point — wires together the CLI, parser, analyser, and output modules.

mod analyzer;
mod cli;
mod models;
mod output;
mod parser;

use anyhow::{Context, Result};
use clap::Parser as ClapParser;
use models::LogLevel;

fn main() -> Result<()> {
    let cli = cli::Cli::parse();

    // ── Read source file ──────────────────────────────────────────────────────
    let content = std::fs::read_to_string(&cli.file)
        .with_context(|| format!("Could not read log file '{}'", cli.file))?;

    // ── Parse every non-blank line ────────────────────────────────────────────
    let mut entries: Vec<models::LogEntry> = content
        .lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(i, line)| parser::parse_line(line, i + 1))
        .collect();

    // ── Apply --filter ────────────────────────────────────────────────────────
    if let Some(ref filter_str) = cli.filter {
        let filter_level = LogLevel::from(filter_str.as_str());
        if matches!(filter_level, LogLevel::Unknown) {
            eprintln!(
                "Warning: '{}' is not a recognised log level. \
                 Valid options: ERROR, WARN, INFO, DEBUG, TRACE",
                filter_str
            );
        }
        entries.retain(|e| e.level == filter_level);
    }

    // ── Analyse ───────────────────────────────────────────────────────────────
    let summary = analyzer::analyze(&entries, cli.top);

    // ── Display ───────────────────────────────────────────────────────────────
    if !cli.quiet {
        output::print_summary(&summary);
    }

    // ── Export ────────────────────────────────────────────────────────────────
    if let Some(ref out_path) = cli.output {
        output::export(&summary, out_path)?;
    }

    Ok(())
}
