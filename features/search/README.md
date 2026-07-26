# blaze search — File Search Tool

> **A blazing-fast file search tool, compatible with `fd`.**

blaze search is the core feature of blaze — a modern replacement for `find` and `fd`. It recursively searches directories for files matching a pattern, with smart filtering, parallel execution, and rich output formatting.

---

## Overview

blaze search scans the filesystem using the `ignore` crate (respecting `.gitignore` and hidden files by default), matches file names against a pattern (regex, glob, or fixed-string), and outputs results with optional color, icons, and metadata.

### Quick Start

```bash
blaze                          # List all files in current directory
blaze 'pattern'                # Regex search for pattern
blaze -g '*.rs'                # Glob: all Rust files
blaze -F 'exact string'        # Fixed-string search
blaze -t d src                 # Find directories under src/
blaze -e rs,ts -H              # .rs and .ts files, including hidden
blaze -S +1M                   # Files larger than 1 MB
blaze -x vim {}                # Open each result in vim
```

---

## Search Modes

blaze supports four search modes, controlled by flags:

| Mode | Flag | Description |
|------|------|-------------|
| **Auto** (default) | (none) | Try regex first; fall back to substring matching |
| **Regex** | `-r`, `--regex` | Force regex interpretation |
| **Glob** | `-g`, `--glob` | Glob-style pattern matching (`*.rs`, `src/**/*.py`) |
| **Fixed** | `-F`, `--fixed-strings` | Literal string search (no regex meta-characters) |

### Smart Case

By default, blaze uses **smart case**:
- If the pattern contains any uppercase characters → case-sensitive
- Otherwise → case-insensitive

Override with `-s` (force case-sensitive) or `-i` (force case-insensitive).

---

## Filtering

### By File Type (`-t`, `--type`)

Filter by file type using a single character:

| Char | Type | Description |
|------|------|-------------|
| `f` | File | Regular files |
| `d` | Directory | Directories |
| `l` | Symlink | Symbolic links |
| `x` | Executable | Files with execute permission (Unix) |
| `e` | Empty | Files with 0 bytes or empty directories |
| `s` | Socket | Unix domain sockets |
| `p` | Pipe | Named pipes (FIFOs) |
| `c` | Character device | Character device files |
| `b` | Block device | Block device files |

### By Extension (`-e`, `--extension`)

Filter by one or more file extensions (comma-separated):
```bash
blaze -e rs           # Only .rs files
blaze -e rs,ts,js     # Only .rs, .ts, or .js files
```

### By Size (`-S`, `--size`)

Filter by file size with `+` (greater than), `-` (less than), or exact:

```bash
blaze -S +1M          # Files larger than 1 MB
blaze -S -500k        # Files smaller than 500 KB
blaze -S 100b         # Files exactly 100 bytes
```

Supported units: `b`, `k`/`kb` (1000), `ki`/`kib` (1024), `m`, `mi`, `g`, `gi`, `t`, `ti`.

### By Time (`--changed-within`, `--changed-before`)

Filter by modification time:

```bash
blaze --changed-within 1h      # Modified within the last hour
blaze --changed-within 2d      # Modified within the last 2 days
blaze --changed-before 30min   # Modified more than 30 minutes ago
blaze --changed-within 2024-01-01  # Modified since Jan 1, 2024
```

Supported units: `s`, `min`, `h`, `d`, `w`, `mon`, `y`. Also accepts ISO date format `YYYY-MM-DD`.

### Exclude Patterns (`-E`, `--exclude`)

Exclude files matching glob patterns (repeatable):
```bash
blaze -E '*.log' -E '*.tmp' -E 'node_modules/**'
```

---

## Output Formats

### List (`-l`, `--list`)
Simple output, one file per line, no icons.

### Long (`-L`, `--long`)
Detailed output with permissions, size, and modification date.

### Default
Colorful output with file type icons and grid layout.

### NUL-separated (`-0`, `--print0`)
Results separated by NUL character, ideal for piping to `xargs -0`.

### Quiet (`-q`, `--quiet`)
Suppress all output — only the exit code matters. Useful for scripts:
```bash
blaze -q 'pattern' && echo 'Found!'
```

---

## Execution

### Execute per result (`-x`, `--exec`)
Run a command for each matched file:
```bash
blaze -x vim {}            # Open each file in vim
blaze -x cp {} {}.bak      # Backup each file
```

Placeholders:
| Placeholder | Expands to |
|-------------|-----------|
| `{}` | Full path |
| `{/}` | Basename (filename only) |
| `{//}` | Parent directory |
| `{.}` | Path without extension |
| `{/.}` | Basename without extension |

### Execute batch (`-X`, `--exec-batch`)
Run a command once with all matched files as arguments:
```bash
blaze -X rm                # Remove all matched files
blaze -X ls -la            # List all matched files
```

---

## Behavior Flags

| Flag | Description |
|------|-------------|
| `-H`, `--hidden` | Include hidden files and directories |
| `-n`, `--no-ignore` | Don't respect `.gitignore` |
| `--no-ignore-vcs` | Don't respect VCS-specific ignores |
| `-u`, `--unrestricted` | Shorthand for `--hidden --no-ignore` |
| `-L`, `--follow` | Follow symbolic links |
| `-p`, `--full-path` | Search full path, not just basename |
| `-d`, `--max-depth NUM` | Maximum search depth |
| `--min-depth NUM` | Minimum search depth |
| `--max-results NUM` | Limit number of results |
| `--one-file-system` | Don't cross filesystem boundaries |
| `--show-errors` | Display filesystem errors |
| `-j`, `--threads NUM` | Thread count for parallel search |
| `-m`, `--modified` | Sort by modification time (newest first) |
| `--color WHEN` | Color: `auto`, `always`, `never` |

---

## Shell Completions

Generate shell completion scripts:

```bash
blaze --generate-completions bash > completions/blaze.bash
blaze --generate-completions zsh > completions/blaze.zsh
blaze --generate-completions fish > completions/blaze.fish
```

Supported shells: `bash`, `zsh`, `fish`, `powershell`, `elvish`.

---

## Architecture

### Module Structure

| Module | Responsibility |
|--------|---------------|
| `src/cli.rs` | CLI argument parsing (clap derive) |
| `src/config.rs` | Runtime configuration from args |
| `src/models.rs` | Core types: `FileType`, `Pattern`, `MatchedFile`, `SizeFilter`, `TimeFilter` |
| `src/walker.rs` | Filesystem traversal, filtering, parallel execution |
| `src/formatter.rs` | Output formatting with colors and icons |
| `src/lib.rs` | Orchestration |

### Data Flow

```
CLI Args → Config → collect_files() → sort_results() → Formatter::print_all()
                ↓                         ↓
          ignore::Walk              rayon par_iter
          (.gitignore,              (parallel filtering
           hidden files)             + pattern matching)
```

### Dependencies

| Crate | Purpose |
|-------|---------|
| `clap` (derive) | CLI argument parsing |
| `regex` | Pattern matching |
| `ignore` | Filesystem walking with `.gitignore` support |
| `rayon` | Parallel filtering |
| `anyhow` | Error handling |
| `termcolor` | Terminal color output |
| `chrono` | Date/time parsing and formatting |
| `globset` | Glob pattern matching |
