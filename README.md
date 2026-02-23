# rs-cli-log-analyzer

A Rust CLI tool that parses plain-text log files and produces a structured summary:
line counts, per-level breakdowns, top recurring error patterns, and an hourly error timeline.

## Features

- **Multi-format parser** — handles `[LEVEL]`, bare-keyword, ISO-timestamp, level-first, and bracketed-timestamp formats; falls back to keyword scanning for unstructured lines
- **Error deduplication** — normalises variable parts (numbers, hex IDs) so variations of the same message are grouped automatically
- **Hourly timeline** — renders an ASCII bar chart of errors/warnings by hour
- **`--filter`** — restrict the analysis to a single log level (ERROR, WARN, INFO, DEBUG, TRACE)
- **JSON export** — full summary serialised with `serde_json`
- **CSV export** — three-section file: scalar stats, top errors, hourly timeline
- **`--quiet`** — suppress terminal output (useful in scripting / CI)
- Zero unsafe code; idiomatic Rust error handling via `anyhow`

## Project Structure

```
rs-cli-log-analyzer/
├── Cargo.toml
└── src/
    ├── main.rs       # Entry point — CLI parsing and orchestration
    ├── cli.rs        # clap derive-macro argument definitions
    ├── models.rs     # Shared types: LogEntry, LogLevel, AnalysisSummary, …
    ├── parser.rs     # Log-line parser (regex patterns + fallback)
    ├── analyzer.rs   # Aggregation engine — counts, top-N, timeline
    └── output.rs     # Terminal display + JSON / CSV export
```

## Dependencies

| Crate | Purpose |
|---|---|
| `clap` (derive) | Argument parsing |
| `serde` + `serde_json` | JSON serialisation |
| `csv` | CSV export |
| `chrono` | Timestamp parsing & formatting |
| `regex` | Log-line pattern matching |
| `anyhow` | Ergonomic error propagation |
| `once_cell` | Compile-once regex statics |

## Building

```bash
# Requires Rust ≥ 1.70 (install via https://rustup.rs)
cargo build --release
# Binary is at target/release/loganalyze
```

## Usage

```
loganalyze [OPTIONS] --file <FILE>

Options:
  -f, --file <FILE>         Path to the log file to analyse
  -F, --filter <LEVEL>      Only include entries at this level (ERROR, WARN, INFO, DEBUG, TRACE)
  -o, --output <PATH>       Export the summary to a file (.json or .csv)
      --top <N>             Number of top error patterns to show [default: 5]
  -q, --quiet               Suppress terminal output
  -h, --help                Print help
  -V, --version             Print version
```

### Examples

```bash
# Analyse a log file
loganalyze --file app.log

# Show only errors
loganalyze --file app.log --filter ERROR

# Export summary to JSON (suppress terminal output)
loganalyze --file app.log --output report.json --quiet

# Export to CSV and show top 10 errors
loganalyze --file app.log --output report.csv --top 10
```

### Sample Output

```
────────────────────────────────────────────────────
  LOG ANALYSIS SUMMARY
────────────────────────────────────────────────────

  File Statistics
  ├─ Total Lines   : 18
  ├─ Parsed Lines  : 17
  ├─ Start Time    : 2024-01-15 10:00:12
  └─ End Time      : 2024-01-15 12:45:19

  Log Level Breakdown
  ├─ ERROR   :      8
  ├─ WARN    :      3
  ├─ INFO    :      5
  ├─ DEBUG   :      1
  ├─ TRACE   :      0
  └─ UNKNOWN :      1

  Top 4 Error Pattern(s)
  ├─ [3×] Connection refused to redis://localhost:<N>
  ├─ [2×] Failed to acquire lock: timeout after 5000ms
  ├─ [2×] Unhandled exception in worker thread: NullPointerException
  └─ [1×] Disk space below threshold: remaining on /dev/sda1

  Error Timeline (by hour)
  ├─ 2024-01-15 10:00  ████████████████████  E:4 W:2
  ├─ 2024-01-15 11:00  ████████████████████  E:4 W:1
  └─ 2024-01-15 12:00  ░░░░░░░░░░░░░░░░░░░░  E:0 W:0

────────────────────────────────────────────────────
```

## Recognised Log Formats

| Format | Example |
|---|---|
| ISO + `[LEVEL]` | `2024-01-15 10:23:45 [ERROR] message` |
| ISO T + `[LEVEL]` | `2024-01-15T10:23:45.123 [WARN] message` |
| Bracketed timestamp | `[2024-01-15 10:23:45] [INFO] message` |
| Bare keyword | `2024-01-15 10:23:45 ERROR message` |
| Level first | `ERROR 2024-01-15 10:23:45 message` |
| Fallback (no timestamp) | `ERROR something went wrong` |

## Running Tests

```bash
cargo test
```
