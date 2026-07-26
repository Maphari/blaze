# Contributing to Blaze

Thank you for considering contributing to Blaze! This guide will help you get started.

## Table of Contents

- [Code of Conduct](#code-of-conduct)
- [Development Setup](#development-setup)
- [Project Architecture](#project-architecture)
- [Adding a New Feature](#adding-a-new-feature)
- [Coding Standards](#coding-standards)
- [Testing](#testing)
- [Pull Request Process](#pull-request-process)
- [Release Process](#release-process)

---

## Code of Conduct

This project is committed to providing a welcoming and inclusive experience for everyone. By participating, you agree to:

- Be respectful and constructive in discussions
- Focus on what is best for the community
- Show empathy towards other community members

---

## Development Setup

### Prerequisites

- **Rust** (stable) — install via [rustup](https://rustup.rs/):
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```
- **System dependencies** (for `git2` and `syntect`):
  - macOS: `brew install libgit2 libonig cmake pkg-config`
  - Ubuntu/Debian: `sudo apt install libgit2-dev libonig-dev cmake pkg-config`
  - Fedora: `sudo dnf install libgit2-devel oniguruma-devel cmake pkgconfig`

### Clone and Build

```bash
git clone <your-fork>/blaze
cd blaze

# Build
cargo build

# Run tests
cargo test

# Run linter
cargo clippy --all-targets
```

The project uses a pinned Rust toolchain defined in `blaze/rust-toolchain.toml`, so the correct version will be used automatically.

### One-Time Setup

```bash
# Install helpful tools
cargo install cargo-audit --locked   # Security auditing

# Generate artefacts (run after changing CLI args)
cargo run --example gen_completions ./completions
cargo run --example gen_man ./man
```

---

## Project Architecture

### Directory Layout

```
blaze/
├── Cargo.toml                     # Dependencies
├── src/
│   ├── main.rs                    # Thin entry point (< 5 lines)
│   ├── lib.rs                     # Orchestrator + module declarations
│   ├── cli.rs                     # CLI argument parsing (clap derive)
│   ├── config.rs                  # Search configuration
│   ├── models.rs                  # Core data types
│   ├── walker.rs                  # Filesystem traversal
│   ├── formatter.rs               # Output formatting
│   ├── bench/                     # Benchmark tool
│   ├── diff/                      # File comparison
│   ├── du/                        # Disk usage analyzer
│   ├── jq/                        # JSON processor
│   ├── log/                       # Log watcher
│   ├── net/                       # Network tools
│   ├── ps/                        # Process viewer
│   ├── rename/                    # File renamer
│   ├── serve/                     # HTTP file server
│   ├── stats/                     # Code statistics
│   └── viewer/                    # File viewer
├── tests/                         # Integration tests (mirrors src/)
├── features/                      # Per-feature documentation
├── completions/                   # Shell completion scripts (regenerated)
├── man/                           # Man pages (regenerated)
├── examples/
│   ├── gen_man.rs                 # Man page generator
│   └── gen_completions.rs         # Completion generator
└── scripts/
    └── install-completions.sh     # Auto-install script
```

### Module Pattern

Each feature follows the same three-file pattern:

```rust
src/feature/
├── mod.rs     // Re-exports public API (e.g., pub use run::run_with_args)
├── cli.rs     // CLI argument parsing with clap derive
└── run.rs     // Orchestrator + core logic
```

Some features also have:
- `config.rs` — Config file loading and merging (viewer, ps, du, serve)
- Shared utility modules (cocomo, json, table, git)

### The Thin Binary Rule

`src/main.rs` MUST be under 10 lines. All logic lives in `lib.rs` and its sub-modules so it can be tested:

```rust
// src/main.rs — DO NOT add business logic here
fn main() {
    if let Err(e) = blaze::run() {
        eprintln!("Error: {e:#}");
        std::process::exit(1);
    }
}
```

---

## Adding a New Feature

Follow these steps to add a new subcommand:

### 1. Create the Module

```bash
mkdir -p src/myfeature/
```

Create three files:

**`src/myfeature/cli.rs`** — CLI argument struct:
```rust
use clap::Parser;

#[derive(Parser, Debug)]
pub struct MyFeatureArgs {
    /// Description of this argument
    #[arg(short = 'n', long = "name")]
    pub name: Option<String>,
}
```

**`src/myfeature/run.rs`** — Orchestrator:
```rust
use anyhow::Result;
use crate::myfeature::cli::MyFeatureArgs;

pub fn run_with_args(args: MyFeatureArgs) -> Result<()> {
    // Your logic here
    Ok(())
}
```

**`src/myfeature/mod.rs`** — Module root:
```rust
pub mod cli;
mod run;

pub use run::run_with_args;
```

### 2. Register in `src/lib.rs`

```rust
pub mod myfeature;
```

### 3. Add to CLI in `src/cli.rs`

```rust
#[derive(Subcommand, Debug)]
pub enum Commands {
    // ... existing commands ...
    /// Description of my feature
    #[command(name = "myfeature")]
    MyFeature(MyFeatureArgs),
}
```

Then add the dispatch in `lib.rs::run()`:
```rust
Commands::MyFeature(args) => crate::myfeature::run_with_args(args),
```

### 4. Add Dependencies to `Cargo.toml`

### 5. Create Integration Tests

```bash
mkdir -p tests/myfeature/
```

Create `tests/myfeature/mod.rs` and `tests/myfeature/cli.rs` with your test logic, then create `tests/myfeature_tests.rs`:
```rust
mod myfeature;
```

### 6. Run Verification

```bash
cargo check
cargo test --test myfeature_tests
cargo clippy --all-targets
```

### 7. Generate Artefacts

```bash
cargo run --example gen_completions ./completions
cargo run --example gen_man ./man
```

### 8. Document

- Update `RULES.md` with the new module reference
- Create `features/myfeature/README.md` with examples
- Update the feature table in `README.md`

---

## Coding Standards

### Always Pass

```bash
cargo fmt -- --check          # Code formatting
cargo clippy --all-targets    # Zero warnings
cargo test                    # All tests passing
cargo audit                   # Zero vulnerabilities
```

### Naming Conventions

| Item | Convention | Example |
|------|-----------|---------|
| Modules | `snake_case` | `file_viewer` |
| Types | `PascalCase` | `ViewerConfig` |
| Functions | `snake_case` | `collect_files()` |
| CLI args | `kebab-case` | `--max-depth` |
| Test functions | `snake_case` | `test_size_filter_parse_plus` |
| Test modules | `snake_case` | `tests/viewer/config.rs` |

### Single Responsibility Principle

**Every file MUST have exactly one responsibility.** A file is for CLI parsing *or* configuration *or* business logic — not a mix. See `RULES.md` §8 for detailed guidance.

If a file exceeds ~250 lines, consider splitting it. Review `RULES.md` §8.5 for before/after examples.

### Error Handling

- Use `anyhow::Result` and `anyhow::bail!` for application errors
- Use `.context()` to add context to errors
- Never use `.unwrap()` or `.expect()` in production code (test code is OK)
- Use `?` operator for propagation

### Project-Specific Conventions

- All subcommand args are parsed via `clap` derive (not builder API)
- All subcommands have `run()` and `run_with_args()` functions
- `run()` calls `Args::parse()`; `run_with_args()` takes parsed args
- Integration tests use `cargo test --test <name>` entry points
- Config files live at `~/.config/blaze/{feature}.toml`
- Use `crate::` paths for internal imports, not `super::`

---

## Testing

### Running Tests

```bash
# Full suite
cargo test

# Specific feature
cargo test --test du_tests
cargo test --test ps_tests -- tree    # Filtered

# E2E binary tests
cargo test --test integration

# Completion tests (requires bash/zsh/fish installed)
cargo test --test completions_tests
```

### Writing Tests

**Unit tests:** Inline `#[cfg(test)]` in the source file testing the function:
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_my_function() {
        assert_eq!(my_function(2), 4);
    }
}
```

**Integration tests:** Create `tests/{feature}/` directory mirroring `src/{feature}/`:
```
tests/
├── myfeature_tests.rs     # Entry point: mod myfeature;
└── myfeature/
    ├── mod.rs             # mod cli; mod run;
    ├── cli.rs             # Test CLI arg parsing
    └── run.rs             # Test core logic
```

Functions used in integration tests are made `pub` with a comment documenting they're public for testability.

### Test Coverage

Each feature should have tests for:
- ✅ CLI argument parsing (valid and invalid inputs)
- ✅ Core business logic (edge cases, error paths)
- ✅ Output formatting (table, JSON, CSV if applicable)
- ✅ Config file merging (if applicable)
- ✅ E2E binary smoke test (add to `tests/integration.rs`)

---

## Pull Request Process

### Before Submitting

1. Create a feature branch: `git checkout -b feat/my-new-feature`
2. Make your changes, committing with clear messages
3. Run the full verification suite:
   ```bash
   cargo fmt -- --check && \
   cargo clippy --all-targets && \
   cargo test && \
   cargo audit
   ```
4. Regenerate artefacts if CLI changed:
   ```bash
   cargo run --example gen_completions ./completions
   cargo run --example gen_man ./man
   ```
5. Update documentation (`RULES.md`, `features/`, `README.md`)

### Commit Messages

Follow [Conventional Commits](https://www.conventionalcommits.org/):

```
feat: add --summary flag to du command
fix: handle empty log files without crashing
docs: update README with new features
refactor: extract size formatting into shared module
test: add E2E tests for log follow mode
chore: update git2 to 0.21
```

### PR Checklist

- [ ] Code compiles with `cargo check` and `cargo build --release`
- [ ] All tests pass (`cargo test`)
- [ ] No clippy warnings (`cargo clippy --all-targets`)
- [ ] Code is formatted (`cargo fmt -- --check`)
- [ ] No security vulnerabilities (`cargo audit`)
- [ ] Updated `CHANGELOG.md`
- [ ] Updated `RULES.md` if adding/changing flags
- [ ] Updated `README.md` feature table if adding new feature
- [ ] Regenerated completions and man pages if CLI changed
- [ ] Added tests for new functionality

---

## Release Process

1. Update version in `blaze/Cargo.toml`
2. Add entry to `CHANGELOG.md`
3. Run full verification suite
4. Regenerate all artefacts:
   ```bash
   cargo run --example gen_completions ./completions
   cargo run --example gen_man ./man
   cargo build --release
   ```
5. Commit: `chore: prepare vX.Y.Z`
6. Tag: `git tag vX.Y.Z && git push --tags`
7. Create GitHub Release with binary from CI artifacts

---

## Getting Help

- Read [`RULES.md`](./RULES.md) — project conventions in full detail
- Read [`features/`](./features/) — per-feature documentation
- Run `blaze <subcommand> --help` — CLI reference
- Open a [GitHub Discussion](https://github.com/maphari/blaze/discussions) for questions

---

*Thank you for contributing to Blaze! 🚀*
