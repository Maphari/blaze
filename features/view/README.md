# blaze view — File Viewer with Syntax Highlighting

> **A `bat`-compatible file viewer with syntax highlighting, paging, git integration, and full style control.**

blaze view displays files in the terminal with syntax highlighting for hundreds of languages, line numbers, git modification markers, and a sophisticated paging system.

---

## Overview

```
blaze view <file>...        # Display file(s) with syntax highlighting
blaze view <file> -l rust   # Force Rust syntax highlighting
blaze view <file> -t Monokai  # Use Monokai theme
```

---

## Features

### Syntax Highlighting

Uses `syntect` (Sublime Text-quality syntax definitions) for highlighting hundreds of languages. Language is auto-detected from file extension:

```bash
blaze view main.rs           # Auto-detected as Rust
blaze view index.html        # Auto-detected as HTML
blaze view -l python script  # Force Python highlighting
```

### Style Components

Control what decorations appear with `--style` (comma-separated):

| Component | Effect |
|-----------|--------|
| `numbers` | Line numbers in the left gutter |
| `grid` | Grid/decorations (`│` separator) |
| `header` | File header (name, language, size) |
| `changes` | Git modification markers (`+`, `-`, ` `) |
| `snip` | Gap indicators between non-contiguous lines (`─── snip ───`) |

Shorthand aliases:
- `default` = `numbers,grid`
- `full` = `numbers,grid,header,changes`
- `plain` = no components
- `auto` = same as `default`

```bash
blaze view --style=full main.rs      # Full decorations
blaze view --style=numbers main.rs   # Line numbers only
blaze view --plain main.rs           # No decorations, just text
```

### Paging

Automatically pipes output through a pager (default: `less -RFX`) when output is a terminal:

```bash
blaze view --paging=always file     # Always use pager
blaze view --paging=never file      # Never use pager
blaze view --pager 'more -c' file   # Custom pager
```

### Line Ranges

Display only specific lines:

```bash
blaze view -r 10:20 main.rs    # Lines 10 through 20
blaze view -r :30 main.rs      # First 30 lines
blaze view -r 40: main.rs      # From line 40 to end
blaze view -r 5 main.rs        # Just line 5
```

### Git Integration

In diff mode (`-d`), show only lines that have uncommitted changes:

```bash
blaze view -d main.rs             # Show only changed lines
blaze view -d --diff-context 5    # 5 context lines around changes
```

### Themes

Choose from dozens of built-in themes:

```bash
blaze view --list-themes          # List all available themes
blaze view -t Monokai main.rs     # Use a specific theme
blaze view --theme-dark Monokai main.rs   # Theme for dark terminals
blaze view --theme-light GitHub main.rs   # Theme for light terminals
```

### Non-printable Characters

Show all characters, including control characters:

```bash
blaze view -A main.rs                       # Show all with caret notation (^I, ^M)
blaze view -A --nonprintable-notation unicode  # Show with Unicode symbols (␉, ␍)
```

### Line Wrapping

```bash
blaze view --wrap=always main.rs    # Always wrap long lines
blaze view --wrap=never main.rs     # Never wrap
blaze view -S main.rs               # Chop (truncate) long lines
```

### Squeeze Blank Lines

```bash
blaze view -s main.rs    # Squeeze consecutive blank lines into one
```

### Multi-file Viewing

View multiple files at once — they will be displayed sequentially:

```bash
blaze view src/main.rs src/lib.rs src/cli.rs
```

### Configuration File

Located at `~/.config/blaze/viewer.toml`:

```toml
theme = "Monokai Extended"
theme_dark = "Monokai Extended"
theme_light = "GitHub"
style = "numbers,grid,header"
paging = "auto"
pager = "less -RFX"
tabs = 4
wrap = "auto"
color = "auto"
binary = "no-printing"
nonprintable_notation = "caret"
map_syntax = ["*.py:Python", "*.rs:Rust", "*.jsx:JavaScript (React JSX)"]
```

### Binary File Detection

Automatically detects binary files (files containing NUL bytes):

```bash
blaze view binary_file              # Shows "binary file" message
blaze view --binary=as-text file    # Force display even for binary
```

---

## CLI Flags Reference

| Flag | Long | Description |
|------|------|-------------|
| `FILE...` | | Files to display |
| `-l` | `--language LANG` | Explicitly set syntax language |
| `-t` | `--theme THEME` | Highlighting theme |
| | `--theme-dark THEME` | Theme for dark terminals |
| | `--theme-light THEME` | Theme for light terminals |
| | `--style COMPONENTS` | Style components: `numbers,grid,header,changes,snip` |
| `-r` | `--line-range RANGE` | Line range (e.g. `10:20`, `:30`, `40:`) |
| `-H` | `--highlight-line RANGE` | Highlight specific lines |
| `-A` | `--show-all` | Show non-printable characters |
| | `--nonprintable-notation NOTATION` | Notation: `caret` or `unicode` |
| `-s` | `--squeeze-blank` | Squeeze consecutive blank lines |
| `-S` | `--chop-long-lines` | Chop (truncate) long lines |
| | `--wrap WHEN` | Line wrapping: `auto`, `always`, `never` |
| | `--tabs NUM` | Tab width (default: 4) |
| | `--color WHEN` | Color: `auto`, `always`, `never` |
| | `--paging WHEN` | Paging: `auto`, `always`, `never` |
| | `--pager CMD` | Custom pager command |
| | `--plain` | Disable all decorations |
| | `--no-line-numbers` | Hide line numbers |
| | `--file-name NAME` | Custom filename (for stdin) |
| | `--binary MODE` | Binary handling: `no-printing`, `as-text` |
| `-d` | `--diff` | Diff mode (show git changes only) |
| | `--diff-context NUM` | Context lines around changes (default: 3) |
| | `--map-syntax PATTERN:LANG` | Map file pattern to language |
| | `--list-themes` | List available themes |
| | `--list-languages` | List available languages |
| | `--cache ACTION` | Manage cache (`build`, `clear`) |
| | `--config-file` | Show config file path |
| | `--config-dir` | Show config directory |
| | `--no-config` | Skip loading config file |

---

## Module Architecture

| Module | Responsibility |
|--------|---------------|
| `viewer/cli.rs` | CLI argument parsing (`ViewArgs`) |
| `viewer/config.rs` | Configuration building, config file loading, theme resolution |
| `viewer/syntax.rs` | Syntax highlighting via `syntect` |
| `viewer/display.rs` | File display logic, line rendering, helpers |
| `viewer/pager.rs` | Pager process management |
| `viewer/git.rs` | Git diff line extraction |
| `viewer/mod.rs` | Orchestration and re-exports |

## Dependencies

| Crate | Purpose |
|-------|---------|
| `syntect` | Syntax highlighting engine |
| `terminal_size` | Terminal dimensions |
| `git2` | Git integration for diff markers |
| `dirs` | Config file directory resolution |
| `toml` | Config file parsing |
| `serde` | Config file deserialization |
