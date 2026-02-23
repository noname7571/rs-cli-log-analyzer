//! Shared data types used across all modules.

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use std::fmt;

// ── Log level ────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LogLevel {
    Error,
    Warning,
    Info,
    Debug,
    Trace,
    Unknown,
}

impl fmt::Display for LogLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LogLevel::Error   => write!(f, "ERROR"),
            LogLevel::Warning => write!(f, "WARN"),
            LogLevel::Info    => write!(f, "INFO"),
            LogLevel::Debug   => write!(f, "DEBUG"),
            LogLevel::Trace   => write!(f, "TRACE"),
            LogLevel::Unknown => write!(f, "UNKNOWN"),
        }
    }
}

impl From<&str> for LogLevel {
    fn from(s: &str) -> Self {
        match s.to_uppercase().as_str() {
            "ERROR" | "ERR"           => LogLevel::Error,
            "WARN"  | "WARNING"       => LogLevel::Warning,
            "INFO"                    => LogLevel::Info,
            "DEBUG" | "DBG"           => LogLevel::Debug,
            "TRACE"                   => LogLevel::Trace,
            _                         => LogLevel::Unknown,
        }
    }
}

// ── Parsed log entry ──────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogEntry {
    /// 1-based line number in the source file.
    pub line_number: usize,
    /// Parsed timestamp, if the format was recognised.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<NaiveDateTime>,
    pub level: LogLevel,
    pub message: String,
    /// Original raw text (never serialised; retained for future debugging).
    #[serde(skip)]
    #[allow(dead_code)]
    pub raw: String,
}

// ── Analysis output types ─────────────────────────────────────────────────────

/// One entry in the top-N error list.
#[derive(Debug, Serialize, Deserialize)]
pub struct TopError {
    pub message: String,
    pub count: usize,
}

/// Aggregated counts for a single hourly bucket.
#[derive(Debug, Serialize, Deserialize)]
pub struct TimelineBucket {
    pub timestamp: String,
    pub error_count: usize,
    pub warning_count: usize,
}

/// Full analysis result — serialised verbatim for JSON / CSV export.
#[derive(Debug, Serialize, Deserialize)]
pub struct AnalysisSummary {
    pub total_lines: usize,
    /// Lines that matched a known level (ERROR / WARN / INFO / DEBUG / TRACE).
    pub parsed_lines: usize,
    pub error_count: usize,
    pub warning_count: usize,
    pub info_count: usize,
    pub debug_count: usize,
    pub trace_count: usize,
    pub unknown_count: usize,
    pub top_errors: Vec<TopError>,
    pub timeline: Vec<TimelineBucket>,
    pub first_entry_time: Option<String>,
    pub last_entry_time: Option<String>,
}
