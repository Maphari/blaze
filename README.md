<div align="center">

# 🔥 Blaze

### The All-in-One Rust CLI Toolkit

**12 developer tools · 1 binary · 332+ passing tests**

[![Rust](https://img.shields.io/badge/rust-2021-blue?style=flat-square&logo=rust)](https://www.rust-lang.org/)
[![CI](https://img.shields.io/badge/CI-GitHub%20Actions-2088FF?style=flat-square&logo=githubactions)](.github/workflows/ci.yml)
[![Docker](https://img.shields.io/badge/Docker-multi--stage-2496ED?style=flat-square&logo=docker)](Dockerfile)
[![License](https://img.shields.io/badge/license-MIT-green?style=flat-square)](LICENSE)

*A blazing-fast file search, viewer, stats, JSON processor, process viewer, disk analyzer, HTTP server, diff tool, benchmark, network tools, log watcher, and file renamer — unified.*

---

**[Install](#-quick-start) · [Features](#-features) · [Usage](#-usage) · [Docker](#-docker) · [Architecture](#%EF%B8%8F-architecture) · [CI/CD](#-cicd) · [Documentation](#-documentation)**

</div>

---

## 🚀 Quick Start

### Prerequisites

Install Rust via [rustup](https://rustup.rs/):

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Build & Run

```bash
# Clone and build
cd blaze

# Run in development mode
cargo run -- <command> [args...]

# Build an optimized release binary
cargo build --release
./target/release/blaze <command> [args...]

# Run tests (all 332+ passing)
cargo test

# Run the linter
cargo clippy --all-targets
```

### Quick Examples

```bash
# Search for Rust files
cargo run -- -g '*.rs'

# View a file with syntax highlighting
cargo run -- view src/main.rs

# Get code statistics
cargo run -- stats .

# Run an HTTP file server (with proper error handling — 403 for permissions, 404 for missing)
cargo run -- serve -p 8080

# Query JSON
cargo run -- jq '.package.name' Cargo.toml

# Show running processes
cargo run -- ps

# Analyze disk usage
cargo run -- du -d 2

# Watch a log file
cargo run -- log -f app.log -F "ERROR"

# Compare two files
cargo run -- diff file1.txt file2.txt

# Benchmark a command
cargo run -- bench -- ls -la

# Scan network ports
cargo run -- net scan localhost -p 1-1024

# Batch rename files
cargo run -- rename -d 'old_' 'new_' *.txt

# Get help for any subcommand
cargo run -- --help
cargo run -- <subcommand> --help
```

### Shell Completions

Blaze includes pre-generated completion files for **bash**, **zsh**, **fish**, **PowerShell**, and **Elvish** in the `completions/` directory (17 files total).

#### Auto-install (recommended)

```bash
# Install completions for your current shell
bash scripts/install-completions.sh

# Or install for a specific shell
bash scripts/install-completions.sh --bash
bash scripts/install-completions.sh --zsh
bash scripts/install-completions.sh --fish
bash scripts/install-completions.sh --all   # All detected shells

# Preview what would be installed (no files changed)
bash scripts/install-completions.sh --dry-run
```

#### Manual install

**Bash:**
```bash
source completions/blaze.bash
mkdir -p ~/.local/share/bash-completion/completions
cp completions/blaze.bash ~/.local/share/bash-completion/completions/blaze
echo 'source ~/.local/share/bash-completion/completions/blaze' >> ~/.bashrc
```

**Zsh:**
```bash
mkdir -p ~/.zsh/completions
cp completions/_blaze completions/_blaze-* ~/.zsh/completions/
echo 'fpath+=(~/.zsh/completions)' >> ~/.zshrc
echo 'autoload -U compinit && compinit' >> ~/.zshrc
```

**Fish:** (fish auto-loads from `~/.config/fish/completions/`)
```bash
cp completions/blaze.fish ~/.config/fish/completions/blaze.fish
```

**Regenerate completions** (if CLI flags change):
```bash
cargo run --example gen_completions ./completions
```

---

## ✨ Features

| # | Feature | Command | Inspired By | Description |
|---|---------|---------|-------------|-------------|
| 🔍 | **Search** | `blaze <pattern>` | `fd` | Find files by regex, glob, or fixed string with smart filtering |
| 👁️ | **View** | `blaze view <file>` | `bat` | Syntax highlighting, paging, git integration, themes |
| 📊 | **Stats** | `blaze stats` | `tokei` | Code statistics + COCOMO cost estimation + Git insights |
| 🔧 | **JQ** | `blaze jq <filter>` | `jq` | JSON querying and transformation |
| ⚙️ | **PS** | `blaze ps` | `procs` / `ps` | Process viewer with filtering, tree view, watch mode |
| 💾 | **DU** | `blaze du` | `du` | Disk usage analyzer with tree, summary, JSON, CSV |
| 🌐 | **Serve** | `blaze serve` | — | Lightweight HTTP file server with search API |
| 📝 | **Diff** | `blaze diff <a> <b>` | `diff` | File comparison with unified & side-by-side views |
| ⏱️ | **Bench** | `blaze bench -- <cmd>` | `hyperfine` | Command benchmarking with statistical reporting |
| 🌍 | **Net** | `blaze net scan/dns/ping` | `nmap` / `dig` / `ping` | Port scanning, DNS lookup, HTTP ping |
| 📋 | **Log** | `blaze log <file>` | `tail -f` / `grep` | Log watcher with filtering, highlighting, JSON/CSV |
| ✏️ | **Rename** | `blaze rename <p> <r>` | `rename` | Batch file renaming with regex and dry-run |
| 💬 | **Shell** | `blaze shell` | — | Interactive REPL for all the above features |

---

## 📖 Usage

### 🔍 Search (`blaze`)

A blazing-fast file finder that respects `.gitignore` and supports multiple search modes:

```bash
blaze                              # List all files in current directory
blaze 'pattern'                    # Regex search
blaze -g '*.rs'                    # Glob: all Rust files
blaze -F 'exact string'            # Fixed-string search
blaze -t d src                     # Find directories under src/
blaze -e rs,ts -H                  # .rs and .ts files, including hidden
blaze -S +1M                       # Files larger than 1 MB
blaze -x vim {}                    # Open each result in vim
blaze -X rm {}                     # Delete all matched files
```

**Search modes:** Auto (try regex then substring), Regex (`-r`), Glob (`-g`), Fixed (`-F`)

**Filters:** File type (`-t`), extension (`-e`), size (`-S`), time (`--changed-within`/`--changed-before`), exclude patterns (`-E`)

**Smart case:** Uppercase in pattern → case-sensitive; lowercase → case-insensitive

---

### 👁️ View (`blaze view`)

Syntax-highlighted file viewer with 100+ themes and full style control:

```bash
blaze view main.rs                 # Auto-detect language
blaze view -l python script        # Force language
blaze view -t Monokai main.rs      # Choose theme
blaze view --style=full main.rs    # Line numbers + grid + header + git changes
blaze view --plain main.rs         # No decorations
blaze view -r 10:20 main.rs        # Lines 10-20 only
blaze view -A main.rs              # Show non-printable characters
blaze view -d main.rs              # Diff mode (show only changed lines)
blaze view --list-themes           # List all available themes
```

**Style components:** `numbers` (line numbers), `grid` (│ separators), `header` (file info), `changes` (git +/- markers), `snip` (gap indicators)

---

### 📊 Stats (`blaze stats`)

Count lines of code per language with optional cost estimation:

```bash
blaze stats                        # Stats for current directory
blaze stats src/                   # Stats for src/
blaze stats -t Rust,Python         # Filter by language
blaze stats -s code                # Sort by code lines
blaze stats --json                 # JSON output
blaze stats --cocomo               # COCOMO cost estimates
blaze stats --cocomo --salary 150000  # Custom salary
blaze stats --git                  # Git author and churn insights
```

**COCOMO:** Computes effort (person-months), duration (months), team size, and cost across Organic, Semi-detached, and Embedded project modes.

---

### 🔧 JQ (`blaze jq`)

jq-compatible JSON processor:

```bash
blaze jq '.package.name' Cargo.toml      # Key lookup
blaze jq -r '.version' Cargo.toml         # Raw string output
blaze jq -c '.dependencies' Cargo.toml    # Compact JSON
blaze jq '.dependencies | keys' Cargo.toml  # Pipeline
blaze jq -s '.' data.jsonl                 # Slurp mode (array wrap)
blaze jq -n '{test: 42}'                   # Construct from scratch
```

---

### ⚙️ PS (`blaze ps`)

Process viewer with filtering and tree view:

```bash
blaze ps                           # All processes sorted by CPU
blaze ps ssh firefox               # OR match keywords
blaze ps --and postgres idle       # AND match all keywords
blaze ps -t                        # Tree view
blaze ps -w 3                      # Watch mode (refresh every 3s)
blaze ps -l                        # Long mode (all columns)
blaze ps -o pid,cpu,mem,command    # Custom columns
blaze ps -U root                   # Filter by user
blaze ps -p 1234                   # Filter by PID
```

---

### 💾 DU (`blaze du`)

Disk usage analyzer:

```bash
blaze du                           # Tree view of current directory
blaze du -d 2 src                  # Max depth 2
blaze du --summary                 # Summary per directory
blaze du --json > report.json      # JSON output
blaze du --csv                     # CSV output
blaze du -s 10M                    # Only entries ≥ 10 MB
blaze du -L 10 --si                # Top 10 with SI units
```

---

### 🌐 Serve (`blaze serve`)

Lightweight HTTP file server with proper error handling:

```bash
blaze serve                        # Start on port 8080
blaze serve -p 3000 -o             # Port 3000 + open browser
blaze serve -d /var/www            # Custom root directory
blaze serve --cors -l              # CORS enabled with logging
blaze serve -a admin:secret        # Password-protected
blaze serve -H 0.0.0.0             # Listen on all interfaces
```

**Error handling:** Returns appropriate status codes — 403 for permission denied, 404 for missing files, 500 for actual server errors.

**API endpoints:** `GET /` (files/directories), `GET /api/health`, `GET /api/search?q=...`

---

### 📝 Diff (`blaze diff`)

File comparison with git integration:

```bash
blaze diff a.txt b.txt              # Unified diff
blaze diff --side-by-side a.txt b.txt  # Side-by-side
blaze diff --git                     # Git unstaged changes
blaze diff -c 5 a.txt b.txt         # 5 context lines
blaze diff -w a.txt b.txt           # Ignore whitespace
```

---

### ⏱️ Bench (`blaze bench`)

Benchmark command execution:

```bash
blaze bench -- ls -la                    # 10 runs, 2 warmup
blaze bench -n 20 -w 5 -- cargo build   # 20 runs, 5 warmup
blaze bench --json -- curl example.com  # JSON output
blaze bench --csv -- mycommand          # CSV output
```

**Statistics:** Min, Max, Mean, Median, Total

---

### 🌍 Net (`blaze net`)

Network diagnostic tools:

```bash
blaze net scan 192.168.1.1 -p 1-1024     # Port scan
blaze net scan example.com -p 80,443 -t 500  # With timeout
blaze net dns example.com                # DNS lookup
blaze net dns example.com -t mx          # MX records
blaze net ping https://example.com       # HTTP ping
blaze net ping example.com -n 10 -i 500  # 10 pings
```

---

### 📋 Log (`blaze log`)

Log file watcher with filtering:

```bash
blaze log app.log                           # View file
blaze log -f app.log                        # Tail mode (follow)
blaze log -n 50 app.log                     # Last 50 lines
blaze log -f -F \"ERROR\" app.log             # Follow errors only
blaze log -v -F \"debug\" app.log             # Invert filter
blaze log -H \"error\" -i app.log             # Case-insensitive highlight
blaze log --output json app.log             # JSON output
```

---

### ✏️ Rename (`blaze rename`)

Batch file renaming with regex:

```bash
blaze rename 'screenshot_' 'img_' *.png     # Basic rename
blaze rename '(.+)\\.jpg$' '$1_old.jpg' *.jpg  # Capture groups
blaze rename .+\\.png$ 'img.png' -R        # Recursive
blaze rename -d 'DSC_' 'photo_' *.jpg      # Dry-run preview
blaze rename -i 'report' 'REPORT' *.txt    # Case-insensitive
```

---

### 💬 Shell (`blaze shell`)

Interactive REPL that wraps all features into a single session:

```bash
blaze shell                          # Start interactive REPL
blaze shell --demo                   # Guided tour of all features
blaze shell commands.txt             # Execute commands from file
blaze shell --prompt '🔥 $ '         # Custom prompt
```

Inside the shell, type any subcommand directly (`search`, `view`, `stats`, etc.),
use Tab for autocompletion, and `help` for guidance.

---

## 🐳 Docker

Blaze includes a multi-stage Dockerfile for reproducible builds and deployment.

### Build

```bash
# Build the Docker image
docker build -t blaze .

# Verify the binary works
docker run --rm blaze --help
```

### Run

```bash
# Serve the current directory
docker run --rm -v "$PWD:/work" -w /work -p 8080:8080 blaze serve -H 0.0.0.0

# Get code statistics
docker run --rm -v "$PWD:/work" -w /work blaze stats .

# Analyze disk usage
docker run --rm -v "$PWD:/work" -w /work blaze du -d 2

# View a file
docker run --rm -v "$PWD:/work" -w /work blaze view Cargo.toml
```

The Dockerfile uses:
- **Multi-stage build** — Rust builder image + Debian slim runtime
- **Dependency caching** — Cargo dependencies are cached in a separate layer
- **Non-root user** — Runs as a non-privileged user by default
- **Minimal image** — Only the ~8 MB binary and ca-certificates in the final image

---

## 🏗️ Architecture

```
blaze/
├── Cargo.toml                  # Dependencies + crates.io metadata
├── Cargo.lock
├── .github/workflows/ci.yml   # CI/CD pipeline (9 jobs)
├── Dockerfile                  # Multi-stage Docker build
├── .dockerignore               # Docker build context filter
├── .gitattributes              # Git line endings & language stats
├── .cargo/                     # Cross-compilation + release config
│   ├── audit.toml              # Security audit exclusions
│   └── config.toml             # Cross-compilation targets + LTO
├── src/
│   ├── main.rs                 # Thin entry point (5 lines)
│   ├── lib.rs                  # Orchestrator + all 13 module declarations
│   ├── cli.rs                  # CLI argument parsing (clap derive)
│   ├── config.rs               # Search configuration
│   ├── models.rs               # Core data types
│   ├── walker.rs               # Filesystem traversal
│   ├── formatter.rs            # Output formatting
│   ├── shell/                  # Interactive REPL
│   ├── bench/                  # Benchmark tool
│   ├── diff/                   # File diff tool
│   ├── du/                     # Disk usage analyzer
│   ├── jq/                     # JSON processor
│   ├── log/                    # Log watcher
│   ├── net/                    # Network tools
│   ├── ps/                     # Process viewer
│   ├── rename/                 # File renamer
│   ├── serve/                  # HTTP file server
│   ├── stats/                  # Code statistics
│   └── viewer/                 # File viewer
├── tests/                      # 332+ integration & unit tests
│   ├── integration.rs
│   └── {feature}_tests.rs/     # Per-module test entry points
├── features/                   # Per-feature documentation
├── completions/                # Shell completion scripts (17 files)
├── man/                        # Man pages for all 13 commands
├── examples/
│   ├── gen_completions.rs      # Completion generator
│   └── gen_man.rs              # Man page generator
├── scripts/
│   └── install-completions.sh  # Completion auto-installer
├── CODE_OF_CONDUCT.md          # Contributor Covenant
├── SECURITY.md                 # Security vulnerability policy
├── SUPPORT.md                  # Getting help guide
├── CONTRIBUTING.md             # Contributor guide
├── RULES.md                    # Project conventions & clean code
└── CHANGELOG.md                # Version history (Keep a Changelog)
```

### Design Principles

| Principle | Practice |
|-----------|----------|
| **Thin binary** | `main.rs` ≤ 5 lines; all logic in `lib.rs` + modules |
| **Single responsibility** | One file = one concern (CLI, config, logic, test) |
| **Test every module** | Integration tests mirror `src/` structure in `tests/` |
| **Config files** | `~/.config/blaze/{feature}.toml` per feature |
| **Man pages** | Auto-generated from clap command definitions |
| **Production ready** | CI/CD, Docker, security audit, cross-compilation |

---

## 🔄 CI/CD

Blaze uses **GitHub Actions** for continuous integration and delivery (`.github/workflows/ci.yml`).

### CI Pipeline (runs on push/PR to `main`)

| Job | Purpose |
|-----|---------|
| **check** | Fast compilation check |
| **fmt** | Rustfmt code formatting check |
| **clippy** | Lint with zero warnings policy |
| **test** | Full test suite on Ubuntu |
| **test-macos** | Cross-platform test on macOS |
| **audit** | `cargo audit` for dependency vulnerabilities |
| **build-release** | Optimized release binary build |
| **artifacts** | Generate completions and man pages |

### Release Pipeline (runs on `v*` tags)

| Step | Action |
|------|--------|
| Build | Release binary with LTO + stripping |
| Checksum | SHA-256 hash of the binary |
| GitHub Release | Auto-create release with binary + checksum |
| Release notes | Auto-generated from commits |

### Local Verification

```bash
# Run the full pre-commit suite
make pre-commit          # fmt + clippy + test + audit

# Or run individual checks
cargo check              # Fast compilation check
cargo clippy --all-targets -- -D warnings  # Lint
cargo test               # All tests
cargo audit              # Security audit
```

### Cross-Compilation

For building on one platform for another (e.g., building Linux binary on macOS),
configure targets in `.cargo/config.toml`:

```bash
# Install cross-compilation targets
rustup target add x86_64-unknown-linux-gnu
rustup target add aarch64-apple-darwin
rustup target add x86_64-pc-windows-msvc

# Cross-compile
cargo build --release --target x86_64-unknown-linux-gnu
```

---

## 📚 Documentation

| Resource | Description |
|----------|-------------|
| [`RULES.md`](./RULES.md) | Project conventions, module references, all flags, testing patterns |
| [`features/`](./features/) | Detailed docs per feature (12 subdirectories) |
| **Man pages** | 13 man pages covering all commands (`man/`) |
| **Shell completions** | 17 files for bash, zsh, fish, powershell, elvish |
| [`CODE_OF_CONDUCT.md`](./CODE_OF_CONDUCT.md) | Community guidelines |
| [`SECURITY.md`](./SECURITY.md) | How to report vulnerabilities |
| [`SUPPORT.md`](./SUPPORT.md) | Where to get help |
| [`CONTRIBUTING.md`](./CONTRIBUTING.md) | How to contribute |
| **Built-in help** | `blaze --help`, `blaze <subcommand> --help` |

---

## 🧪 Testing

```bash
# Run all tests (332+ across all suites)
cargo test

# Run tests for a specific feature
cargo test --test log_tests
cargo test --test du_tests
cargo test --test ps_tests
cargo test --test serve_tests

# Run linter (zero warnings required)
cargo clippy --all-targets -- -D warnings

# Security audit
cargo audit

# Build release
cargo build --release
```

**Test stats:** 332+ tests across 18 test suites — all passing.

---

## 🛠️ Dependencies

| Crate | Feature |
|-------|---------|
| `clap` 4 (derive) | CLI argument parsing across all subcommands |
| `ignore` 0.4 | Gitignore-aware file walking (search) |
| `rayon` 1 | Parallel file filtering |
| `syntect` 5 | Syntax highlighting (viewer) |
| `tokei` 14 | Code counting engine (stats) |
| `jaq-core/std` 3 | jq-compatible filter engine |
| `sysinfo` 0.33 | Cross-platform process info (ps) |
| `tiny_http` 0.12 | HTTP server (serve) |
| `git2` 0.21 | Git integration (viewer, stats, diff) |
| `rustyline` 15 | Interactive REPL (shell) |
| `serde` + `toml` | Config file deserialization |
| `regex` 1 | Pattern matching (search, rename) |

---

## 🤝 Community

- **Contributing** — See [`CONTRIBUTING.md`](./CONTRIBUTING.md)
- **Code of Conduct** — See [`CODE_OF_CONDUCT.md`](./CODE_OF_CONDUCT.md)
- **Security** — Report vulnerabilities via [`SECURITY.md`](./SECURITY.md)
- **Support** — See [`SUPPORT.md`](./SUPPORT.md) for help channels

<div align="center">

*Built with ❤️ in Rust*

</div>
