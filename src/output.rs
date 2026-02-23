//! Terminal display and file-export helpers.
//!
//! - [`print_summary`] renders a human-readable report to stdout.
//! - [`export`]        writes JSON (full summary) or CSV to a file.

use crate::models::AnalysisSummary;
use anyhow::{Context, Result};
use std::path::Path;

// ── Terminal output ───────────────────────────────────────────────────────────

/// Print a styled summary to stdout.
pub fn print_summary(summary: &AnalysisSummary) {
    let hr = "─".repeat(52);

    println!("\n{}", hr);
    println!("  LOG ANALYSIS SUMMARY");
    println!("{}\n", hr);

    // ── File stats ────────────────────────────────────────
    println!("  File Statistics");
    println!("  ├─ Total Lines   : {}", summary.total_lines);
    println!("  ├─ Parsed Lines  : {}", summary.parsed_lines);
    match (&summary.first_entry_time, &summary.last_entry_time) {
        (Some(first), Some(last)) => {
            println!("  ├─ Start Time    : {}", first);
            println!("  └─ End Time      : {}", last);
        }
        _ => println!("  └─ Timestamps    : none detected"),
    }

    // ── Level breakdown ───────────────────────────────────
    println!();
    println!("  Log Level Breakdown");
    println!("  ├─ ERROR   : {:>6}", summary.error_count);
    println!("  ├─ WARN    : {:>6}", summary.warning_count);
    println!("  ├─ INFO    : {:>6}", summary.info_count);
    println!("  ├─ DEBUG   : {:>6}", summary.debug_count);
    println!("  ├─ TRACE   : {:>6}", summary.trace_count);
    println!("  └─ UNKNOWN : {:>6}", summary.unknown_count);

    // ── Top error patterns ────────────────────────────────
    if !summary.top_errors.is_empty() {
        println!();
        println!("  Top {} Error Pattern(s)", summary.top_errors.len());
        let last = summary.top_errors.len() - 1;
        for (i, e) in summary.top_errors.iter().enumerate() {
            let prefix = if i == last { "└─" } else { "├─" };
            println!("  {} [{}×] {}", prefix, e.count, e.message);
        }
    }

    // ── Hourly error timeline ─────────────────────────────
    if !summary.timeline.is_empty() {
        println!();
        println!("  Error Timeline (by hour)");
        let max_errors = summary
            .timeline
            .iter()
            .map(|b| b.error_count)
            .max()
            .unwrap_or(1)
            .max(1);
        let last = summary.timeline.len() - 1;
        for (i, bucket) in summary.timeline.iter().enumerate() {
            let filled = (bucket.error_count * 20) / max_errors;
            let bar = format!("{}{}", "█".repeat(filled), "░".repeat(20 - filled));
            let prefix = if i == last { "└─" } else { "├─" };
            println!(
                "  {} {}  {}  E:{} W:{}",
                prefix, bucket.timestamp, bar, bucket.error_count, bucket.warning_count
            );
        }
    }

    println!("\n{}", hr);
}

// ── File export ───────────────────────────────────────────────────────────────

/// Detect the output format from the file extension and delegate accordingly.
pub fn export(summary: &AnalysisSummary, path: &str) -> Result<()> {
    let ext = Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    match ext.as_str() {
        "json" => export_json(summary, path),
        "csv"  => export_csv(summary, path),
        other  => anyhow::bail!(
            "Unsupported output format '.{}'. Use .json or .csv",
            other
        ),
    }
}

/// Serialise the entire [`AnalysisSummary`] as pretty-printed JSON.
fn export_json(summary: &AnalysisSummary, path: &str) -> Result<()> {
    let json = serde_json::to_string_pretty(summary)
        .context("Failed to serialise summary to JSON")?;
    std::fs::write(path, json)
        .with_context(|| format!("Failed to write to '{}'", path))?;
    println!("\n  ✓ Exported JSON  → {}", path);
    Ok(())
}

/// Write the summary as a multi-section CSV file:
///
/// 1. **Stats** — key/value pair for every scalar metric.
/// 2. **Top errors** — message + count.
/// 3. **Timeline** — hourly error/warning counts.
fn export_csv(summary: &AnalysisSummary, path: &str) -> Result<()> {
    let mut wtr = csv::Writer::from_path(path)
        .with_context(|| format!("Failed to create '{}'", path))?;

    // Section 1 — scalar stats (2 columns)
    wtr.write_record(["metric", "value"])?;
    let stats: &[(&str, String)] = &[
        ("total_lines",    summary.total_lines.to_string()),
        ("parsed_lines",   summary.parsed_lines.to_string()),
        ("error_count",    summary.error_count.to_string()),
        ("warning_count",  summary.warning_count.to_string()),
        ("info_count",     summary.info_count.to_string()),
        ("debug_count",    summary.debug_count.to_string()),
        ("trace_count",    summary.trace_count.to_string()),
        ("unknown_count",  summary.unknown_count.to_string()),
        ("first_entry_time", summary.first_entry_time.clone().unwrap_or_default()),
        ("last_entry_time",  summary.last_entry_time.clone().unwrap_or_default()),
    ];
    for (k, v) in stats {
        wtr.write_record([*k, v.as_str()])?;
    }
    // Blank separator
    wtr.write_record(["", ""])?;

    // Section 2 — top errors (2 columns)
    wtr.write_record(["top_error_message", "count"])?;
    for e in &summary.top_errors {
        wtr.write_record([e.message.as_str(), &e.count.to_string()])?;
    }
    wtr.write_record(["", ""])?;

    // Section 3 — timeline (3 columns)
    wtr.write_record(["hour_bucket", "error_count", "warning_count"])?;
    for bucket in &summary.timeline {
        wtr.write_record([
            bucket.timestamp.as_str(),
            &bucket.error_count.to_string(),
            &bucket.warning_count.to_string(),
        ])?;
    }

    wtr.flush()?;
    println!("\n  ✓ Exported CSV   → {}", path);
    Ok(())
}
