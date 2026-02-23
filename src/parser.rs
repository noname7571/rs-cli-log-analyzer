//! Log-line parser.
//!
//! Tries a prioritised list of regex patterns against each raw line.
//! Falls back to a keyword scan for lines that have no timestamp.

use crate::models::{LogEntry, LogLevel};
use chrono::NaiveDateTime;
use once_cell::sync::Lazy;
use regex::Regex;

// ── Compiled patterns ─────────────────────────────────────────────────────────

/// Each pattern **must** expose the named groups `ts`, `level`, and `msg`.
static PATTERNS: Lazy<Vec<Regex>> = Lazy::new(|| {
    vec![
        // 1. ISO timestamp + bracketed level
        //    2024-01-15 10:23:45.123 [ERROR] message
        //    2024-01-15T10:23:45     [WARN]  message
        Regex::new(
            r"^(?P<ts>\d{4}-\d{2}-\d{2}[T ]\d{2}:\d{2}:\d{2}(?:\.\d+)?)\s+\[(?P<level>[A-Za-z]+)\]\s+(?P<msg>.+)$",
        ).unwrap(),

        // 2. Bracketed timestamp + bracketed level
        //    [2024-01-15 10:23:45] [ERROR] message
        Regex::new(
            r"^\[(?P<ts>\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2})\]\s+\[(?P<level>[A-Za-z]+)\]\s+(?P<msg>.+)$",
        ).unwrap(),

        // 3. ISO timestamp + bare level keyword (no brackets)
        //    2024-01-15 10:23:45 ERROR message
        Regex::new(
            r"^(?P<ts>\d{4}-\d{2}-\d{2}[T ]\d{2}:\d{2}:\d{2}(?:\.\d+)?)\s+(?P<level>ERROR|WARN(?:ING)?|INFO|DEBUG|TRACE)\s+(?P<msg>.+)$",
        ).unwrap(),

        // 4. Level first, then ISO timestamp
        //    ERROR 2024-01-15 10:23:45 message
        Regex::new(
            r"^(?P<level>ERROR|WARN(?:ING)?|INFO|DEBUG|TRACE)\s+(?P<ts>\d{4}-\d{2}-\d{2}[T ]\d{2}:\d{2}:\d{2}(?:\.\d+)?)\s+(?P<msg>.+)$",
        ).unwrap(),
    ]
});

/// Fallback — find a level keyword anywhere in the line (no timestamp extracted).
static LEVEL_ANYWHERE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"\b(?P<level>ERROR|WARN(?:ING)?|INFO|DEBUG|TRACE)\b").unwrap()
});

// ── Timestamp parsing ─────────────────────────────────────────────────────────

const TS_FORMATS: &[&str] = &[
    "%Y-%m-%d %H:%M:%S%.f",
    "%Y-%m-%d %H:%M:%S",
    "%Y-%m-%dT%H:%M:%S%.f",
    "%Y-%m-%dT%H:%M:%S",
];

fn parse_timestamp(raw: &str) -> Option<NaiveDateTime> {
    // Normalise the T separator so all formats go through the same paths.
    let normalised = raw.replace('T', " ");
    TS_FORMATS
        .iter()
        .find_map(|fmt| NaiveDateTime::parse_from_str(&normalised, fmt).ok())
}

// ── Public API ────────────────────────────────────────────────────────────────

/// Parse a single log line into a [`LogEntry`].
///
/// Never fails — unrecognised lines become `LogLevel::Unknown` entries.
pub fn parse_line(raw: &str, line_number: usize) -> LogEntry {
    let trimmed = raw.trim();

    // Try each structured pattern first.
    for pattern in PATTERNS.iter() {
        if let Some(caps) = pattern.captures(trimmed) {
            return LogEntry {
                line_number,
                timestamp: parse_timestamp(&caps["ts"]),
                level:     LogLevel::from(&caps["level"]),
                message:   caps["msg"].trim().to_string(),
                raw:       raw.to_string(),
            };
        }
    }

    // Fallback: level keyword scan, no timestamp.
    let level = LEVEL_ANYWHERE
        .captures(trimmed)
        .map(|caps| LogLevel::from(&caps["level"]))
        .unwrap_or(LogLevel::Unknown);

    LogEntry {
        line_number,
        timestamp: None,
        level,
        message: trimmed.to_string(),
        raw: raw.to_string(),
    }
}

// ── Unit tests ────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_bracketed_level() {
        let entry = parse_line("2024-01-15 10:23:45 [ERROR] connection refused", 1);
        assert_eq!(entry.level, LogLevel::Error);
        assert_eq!(entry.message, "connection refused");
        assert!(entry.timestamp.is_some());
    }

    #[test]
    fn parses_bare_level() {
        let entry = parse_line("2024-01-15T10:23:45 WARN retry attempt 1", 2);
        assert_eq!(entry.level, LogLevel::Warning);
        assert!(entry.timestamp.is_some());
    }

    #[test]
    fn fallback_no_timestamp() {
        let entry = parse_line("ERROR something went wrong", 3);
        assert_eq!(entry.level, LogLevel::Error);
        assert!(entry.timestamp.is_none());
    }

    #[test]
    fn unknown_level_for_plain_text() {
        let entry = parse_line("just a plain log line", 4);
        assert_eq!(entry.level, LogLevel::Unknown);
    }
}
