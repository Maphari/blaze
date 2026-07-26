# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.0.1] — 2026-07-25

### Added

- **`blaze shell`** — Interactive REPL wrapping all 12 features into a single discoverable session
  - Tab completion for all commands and flags
  - Command history with configurable size
  - Demo mode for guided walkthrough of all features
  - Script mode for batch execution of commands from file
  - Colored prompts, custom prompt string, monochrome mode
- **Shell config file** (`~/.config/blaze/shell.toml`) — persist prompt, history size, colors
- **Makefile** — shorthand commands for build, test, lint, audit, completions, release
- `--config-file` and `--config-dir` flags for `blaze shell`

### Changed

- **Refactored dispatch logic** — Extracted shared `dispatch_subcommand()` to eliminate code duplication
- **Fixed search arg fallback** — Parse errors now propagate instead of being silently swallowed
- **Fixed demo steps** — jq now uses null-input mode (`-n 42`), rename uses correct `-n` flag
- **Removed unused `_args` parameter** from `handle_command`

### Tests

- 18 new shell tests: CLI flags, config merging, error paths
- 376 total tests across 18 test suites

## [1.0.0] — 2026-07-25

### Added

- **12 integrated developer tools** in a single binary:
  - `blaze <pattern>` — File search (fd-compatible) with regex, glob, fixed-string, smart case, size/time filtering, exec
  - `blaze view <file>` — File viewer (bat-compatible) with syntax highlighting, 100+ themes, paging, git integration, style components
  - `blaze stats <path>` — Code statistics (tokei-compatible) with per-language counts, COCOMO cost estimation, Git insights
  - `blaze jq <filter>` — JSON processor (jq-compatible) with filter expressions, slurp, null-input, multiple output formats
  - `blaze ps` — Process viewer (procs-compatible) with filtering, tree view, watch mode, customizable columns, config file
  - `blaze du <path>` — Disk usage analyzer with tree, summary, JSON, CSV, sorting, filtering, config file
  - `blaze serve` — HTTP file server with directory listing, CORS, basic auth, logging, search API
  - `blaze diff <a> <b>` — File comparison with unified & side-by-side views, git diff integration
  - `blaze bench -- <cmd>` — Command benchmarking with warmup, statistical reporting
  - `blaze net scan/dns/ping` — Network diagnostics: port scanning, DNS lookup, HTTP ping
  - `blaze log <file>` — Log watcher with tail mode, filtering, highlighting, JSON/CSV output
  - `blaze rename <p> <r>` — Batch file renamer with regex, dry-run, recursive mode

### Infrastructure

- CI/CD via GitHub Actions (build, test, clippy on push/PR)
- Shell completions for Bash, Zsh, Fish, PowerShell, Elvish (16 files)
- Auto-install script for shell completions (`scripts/install-completions.sh`)
- Man pages for all subcommands (10 files)
- 357+ integration and unit tests across 17 test suites
- Comprehensive `RULES.md` with project conventions and clean code guidelines
- Detailed feature documentation in `features/` (12 subdirectories)
- MIT License

### Build

- Rust edition 2021, stable toolchain
- ~11 MB release binary
- Zero clippy warnings
