# blaze log — Log Watcher

> **A log file watcher with tail mode, filtering, highlighting, and multiple output formats.**

blaze log watches and filters log files with support for tail mode, regex filtering, ANSI highlighting, and JSON/CSV output.

---

## Overview

```bash
blaze log app.log                        # View entire file
blaze log -f app.log                     # Tail mode (follow)
blaze log -n 50 app.log                  # Last 50 lines
blaze log -f -F "ERROR" app.log          # Follow ERROR lines only
blaze log -v -F "debug" app.log          # All lines except debug
blaze log -H "error" -i app.log          # Case-insensitive highlight
blaze log --output json app.log          # JSON output
blaze log -f system.log -F "CRITICAL"    # Follow critical errors
```

---

## Features

### Tail Mode (`-f`, `--follow`)

Continuously watch a log file for new lines — similar to `tail -f`:

```bash
blaze log -f app.log                     # Watch app.log for new lines
blaze log -f -F "ERROR" app.log          # Watch and filter errors only
```

blaze remembers the current file position and reads only new content on each poll cycle (every 500ms).

### Tail N Lines (`-n`, `--tail`)

Show only the last N lines:

```bash
blaze log -n 10 app.log                  # Last 10 lines
blaze log -n 100 app.log                 # Last 100 lines
```

### Filtering (`-F`, `--filter`)

Filter lines matching a pattern (case-insensitive substring match):

```bash
blaze log -F "ERROR" app.log             # Show ERROR lines only
blaze log -F "192.168.1." app.log        # IP address filter
blaze log -f -F "CRITICAL" system.log    # Watch critical events
```

### Invert Match (`-v`, `--invert-match`)

Show lines that do NOT match the filter:

```bash
blaze log -v -F "DEBUG" app.log          # Show everything except DEBUG lines
blaze log -v -F "INFO" app.log           # Hide INFO lines
```

### Case-insensitive (`-i`, `--ignore-case`)

Filter case-insensitively:

```bash
blaze log -F "error" -i app.log          # Match ERROR, Error, error
blaze log -v -F "WARN" -i app.log        # Exclude all case variants of WARN
```

### Highlighting (`-H`, `--highlight`)

Highlight matching patterns with ANSI color (yellow):

```bash
blaze log -H -F "ERROR" app.log          # Highlight ERROR lines
blaze log -H -F "WARN" app.log           # Highlight WARN lines
```

Combined with filtering:
```bash
blaze log -H -F "ERROR" -i app.log       # Case-insensitive highlight
```

### Output Formats

**Text (default):** Plain text output with optional ANSI highlighting.

**JSON (`--output json`):**
```json
{"line": "2024-01-15 10:30:00 ERROR: Connection timeout"}
{"line": "2024-01-15 10:31:00 WARN: Retry attempt 2"}
```

**CSV (`--output csv`):**
```
"2024-01-15 10:30:00 ERROR: Connection timeout"
"2024-01-15 10:31:00 WARN: Retry attempt 2"
```

### Multiple Files

Watch multiple log files simultaneously:

```bash
blaze log app.log server.log db.log      # View all files
blaze log -f app.log system.log          # Follow multiple files
```

### Stdin Mode

Read log data from stdin:

```bash
tail -f app.log | blaze log -F "ERROR"  # Pipe through blaze for highlighting
docker logs -f mycontainer | blaze log -H -F "ERROR"
```

---

## Examples

```bash
# Basic file view
blaze log app.log

# Follow mode
blaze log -f app.log

# Last 50 lines
blaze log -n 50 app.log

# Filter and follow
blaze log -f -F "ERROR" app.log

# Invert match
blaze log -v -F "DEBUG" app.log

# Case-insensitive highlight
blaze log -H -F "WARN" -i app.log

# JSON output for analysis
blaze log --output json app.log

# Watch system critical events
blaze log -f system.log -F "CRITICAL"

# Pipe stdin through filter
tail -f -n 0 app.log | blaze log -F "ERROR"
```

---

## CLI Flags Reference

| Flag | Long | Description |
|------|------|-------------|
| `FILE...` | | Log file(s) to watch/read |
| `-f` | `--follow` | Follow mode: tail and wait for new lines |
| `-n` | `--tail NUM` | Show last N lines (default: all) |
| `-F` | `--filter PATTERN` | Filter lines matching pattern |
| `-v` | `--invert-match` | Invert filter: show non-matching lines |
| `-H` | `--highlight PATTERN` | Highlight matching pattern |
| `-i` | `--ignore-case` | Case-insensitive filtering |
| `-o` | `--output FORMAT` | Output format: `text`, `json`, `csv` |

---

## Module Architecture

| Module | Responsibility |
|--------|---------------|
| `log/cli.rs` | CLI argument parsing (`LogArgs`) |
| `log/run.rs` | File reading, tail mode, filtering, highlighting, output formatting |
| `log/mod.rs` | Module root and re-exports |

## Dependencies

| Crate | Purpose |
|-------|---------|
| (none) | Pure std — uses `std::fs`, `std::io`, `std::thread` |
