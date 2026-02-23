//! Log analysis engine.
//!
//! Iterates over parsed [`LogEntry`] values and produces an [`AnalysisSummary`]
//! containing level counts, top-N normalised error patterns, and an hourly error/warning timeline.

use crate::models::{AnalysisSummary, LogEntry, LogLevel, TimelineBucket, TopError};
use chrono::Timelike;
use once_cell::sync::Lazy;
use regex::Regex;
use std::collections::HashMap;

// ── Message normalisation ─────────────────────────────────────────────────────

/// Strip variable parts (decimal integers, hex strings, UUIDs) so that
/// messages that differ only in runtime values are counted as the same pattern.
static VARIABLE_PARTS: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"\b(?:0x[0-9a-fA-F]+|[0-9a-fA-F]{32}|\d+)\b").unwrap()
});

fn normalize_message(msg: &str) -> String {
    let stripped = VARIABLE_PARTS.replace_all(msg.trim(), "<N>").to_string();
    // Cap length so the display stays readable.
    if stripped.len() > 120 {
        format!("{}…", &stripped[..120])
    } else {
        stripped
    }
}

// ── Public API ────────────────────────────────────────────────────────────────

/// Analyse a slice of [`LogEntry`] values and return an [`AnalysisSummary`].
///
/// `top_n` controls how many error patterns appear in `summary.top_errors`.
pub fn analyze(entries: &[LogEntry], top_n: usize) -> AnalysisSummary {
    let mut error_count   = 0usize;
    let mut warning_count = 0usize;
    let mut info_count    = 0usize;
    let mut debug_count   = 0usize;
    let mut trace_count   = 0usize;
    let mut unknown_count = 0usize;

    // normalised message → occurrence count
    let mut error_freq: HashMap<String, usize> = HashMap::new();
    // "YYYY-MM-DD HH:00" → (error_count, warning_count)
    let mut timeline: HashMap<String, (usize, usize)> = HashMap::new();

    let mut first_ts = None::<chrono::NaiveDateTime>;
    let mut last_ts  = None::<chrono::NaiveDateTime>;

    for entry in entries {
        match entry.level {
            LogLevel::Error => {
                error_count += 1;
                let key = normalize_message(&entry.message);
                *error_freq.entry(key).or_insert(0) += 1;
            }
            LogLevel::Warning => warning_count += 1,
            LogLevel::Info    => info_count    += 1,
            LogLevel::Debug   => debug_count   += 1,
            LogLevel::Trace   => trace_count   += 1,
            LogLevel::Unknown => unknown_count += 1,
        }

        if let Some(ts) = entry.timestamp {
            // Bucket by hour: strip minutes and seconds.
            let bucket_key = format!(
                "{}-{:02}-{:02} {:02}:00",
                ts.format("%Y"),
                ts.format("%m"),
                ts.format("%d"),
                ts.hour()
            );
            let bucket = timeline.entry(bucket_key).or_insert((0, 0));
            match entry.level {
                LogLevel::Error   => bucket.0 += 1,
                LogLevel::Warning => bucket.1 += 1,
                _ => {}
            }

            match first_ts {
                None                        => first_ts = Some(ts),
                Some(existing) if ts < existing => first_ts = Some(ts),
                _ => {}
            }
            match last_ts {
                None                        => last_ts = Some(ts),
                Some(existing) if ts > existing => last_ts = Some(ts),
                _ => {}
            }
        }
    }

    // Build top-N error list, sorted descending by count.
    let mut top_errors: Vec<TopError> = error_freq
        .into_iter()
        .map(|(message, count)| TopError { message, count })
        .collect();
    top_errors.sort_by(|a, b| b.count.cmp(&a.count).then(a.message.cmp(&b.message)));
    top_errors.truncate(top_n);

    // Build sorted timeline.
    let mut timeline_buckets: Vec<TimelineBucket> = timeline
        .into_iter()
        .map(|(ts, (ec, wc))| TimelineBucket {
            timestamp:     ts,
            error_count:   ec,
            warning_count: wc,
        })
        .collect();
    timeline_buckets.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));

    // "parsed_lines" = lines that had a recognised level (not Unknown).
    let parsed_lines = entries
        .iter()
        .filter(|e| !matches!(e.level, LogLevel::Unknown))
        .count();

    AnalysisSummary {
        total_lines:      entries.len(),
        parsed_lines,
        error_count,
        warning_count,
        info_count,
        debug_count,
        trace_count,
        unknown_count,
        top_errors,
        timeline:         timeline_buckets,
        first_entry_time: first_ts.map(|t| t.format("%Y-%m-%d %H:%M:%S").to_string()),
        last_entry_time:  last_ts.map(|t| t.format("%Y-%m-%d %H:%M:%S").to_string()),
    }
}

// ── Unit tests ────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::LogLevel;
    use chrono::NaiveDateTime;

    fn make_entry(level: LogLevel, msg: &str, ts: Option<&str>) -> LogEntry {
        LogEntry {
            line_number: 1,
            timestamp:   ts.and_then(|s| NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S").ok()),
            level,
            message:     msg.to_string(),
            raw:         String::new(),
        }
    }

    #[test]
    fn counts_levels_correctly() {
        let entries = vec![
            make_entry(LogLevel::Error,   "boom",    None),
            make_entry(LogLevel::Error,   "boom",    None),
            make_entry(LogLevel::Warning, "careful", None),
            make_entry(LogLevel::Info,    "ok",      None),
        ];
        let summary = analyze(&entries, 5);
        assert_eq!(summary.error_count,   2);
        assert_eq!(summary.warning_count, 1);
        assert_eq!(summary.info_count,    1);
    }

    #[test]
    fn top_errors_respect_top_n() {
        // Use purely alphabetic messages so normalisation leaves them distinct.
        let msgs = ["alpha", "beta", "gamma", "delta", "epsilon",
                    "zeta", "eta", "theta", "iota", "kappa"];
        let entries: Vec<LogEntry> = msgs
            .iter()
            .map(|m| make_entry(LogLevel::Error, m, None))
            .collect();
        let summary = analyze(&entries, 3);
        assert_eq!(summary.top_errors.len(), 3);
    }

    #[test]
    fn timeline_buckets_by_hour() {
        let entries = vec![
            make_entry(LogLevel::Error, "e", Some("2024-01-15 10:00:00")),
            make_entry(LogLevel::Error, "e", Some("2024-01-15 10:30:00")),
            make_entry(LogLevel::Error, "e", Some("2024-01-15 11:00:00")),
        ];
        let summary = analyze(&entries, 5);
        assert_eq!(summary.timeline.len(), 2);
    }
}
