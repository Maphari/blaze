#!/usr/bin/env bash
#
# install-completions.sh — Auto-detect shell and install blaze completions.
#
# Usage:
#   bash scripts/install-completions.sh              # Install for current shell
#   bash scripts/install-completions.sh --bash        # Force bash
#   bash scripts/install-completions.sh --zsh         # Force zsh
#   bash scripts/install-completions.sh --fish        # Force fish
#   bash scripts/install-completions.sh --all         # Install for all detected shells
#   bash scripts/install-completions.sh --help        # Show help
#
# The script auto-detects your current shell and copies the matching
# completion file from `completions/` to the standard completion directory.
# It also appends the necessary sourcing line to your shell rc file.
#
# Supported shells: bash, zsh, fish
# Also generates: powershell (no auto-install), elvish (no auto-install)

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
COMPLETIONS_DIR="$SCRIPT_DIR/completions"
DRY_RUN=false

# ─── Colors ──────────────────────────────────────────────────────────────
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
CYAN='\033[0;36m'
NC='\033[0m' # No Color

info()  { echo -e "${CYAN}info${NC}  $*"; }
ok()    { echo -e "${GREEN}ok${NC}    $*"; }
warn()  { echo -e "${YELLOW}warn${NC}  $*"; }

# ─── Help ────────────────────────────────────────────────────────────────
show_help() {
    cat <<EOF
install-completions.sh — Install blaze shell completions

Usage:
  bash install-completions.sh              Auto-install for current shell
  bash install-completions.sh --bash       Install bash completions
  bash install-completions.sh --zsh        Install zsh completions
  bash install-completions.sh --fish       Install fish completions
  bash install-completions.sh --all        Install for bash, zsh, and fish
  bash install-completions.sh --dry-run    Show what would be installed
  bash install-completions.sh --help       Show this help

The completion files must already exist in completions/.
Regenerate them with: cargo run --example gen_completions
EOF
    exit 0
}

# ─── Parse args ──────────────────────────────────────────────────────────
TARGET_SHELL=""
while [[ $# -gt 0 ]]; do
    case "$1" in
        --bash) TARGET_SHELL="bash" ;;
        --zsh)  TARGET_SHELL="zsh" ;;
        --fish) TARGET_SHELL="fish" ;;
        --all)  TARGET_SHELL="all" ;;
        --dry-run) DRY_RUN=true ;;
        --help|-h) show_help ;;
        *) warn "Unknown option: $1"; show_help ;;
    esac
    shift
done

# ─── Detect current shell ────────────────────────────────────────────────
detect_shell() {
    local shell_name
    shell_name="$(basename "${SHELL:-/bin/bash}")"
    case "$shell_name" in
        bash|zsh|fish) echo "$shell_name" ;;
        *) echo "bash" ;;  # Fallback to bash
    esac
}

if [[ -z "$TARGET_SHELL" ]]; then
    TARGET_SHELL="$(detect_shell)"
    info "Detected shell: $TARGET_SHELL"
fi

# ─── Validate completion files exist ──────────────────────────────────────
ensure_completions() {
    if [[ ! -d "$COMPLETIONS_DIR" ]]; then
        echo "Error: completions directory not found at $COMPLETIONS_DIR"
        echo "Run 'cargo run --example gen_completions' first."
        exit 1
    fi
}

# ─── Install functions ────────────────────────────────────────────────────

# install_bash: copy blaze.bash, then append to .bashrc if not already sourced
install_bash() {
    local src="$COMPLETIONS_DIR/blaze.bash"
    local dst_dir="${BASH_COMPLETION_DIR:-${XDG_DATA_HOME:-$HOME/.local/share}/bash-completion/completions}"
    local dst="$dst_dir/blaze"
    local rc_file="${BASH_RC:-$HOME/.bashrc}"

    if [[ ! -f "$src" ]]; then
        warn "bash completion file not found: $src"
        return 1
    fi

    info "Installing bash completions..."
    if $DRY_RUN; then
        echo "  Would copy:  $src → $dst"
        echo "  Would add to: $rc_file"
        return 0
    fi

    mkdir -p "$dst_dir"
    cp "$src" "$dst"
    ok "Copied to $dst"

    # Add sourcing to rc file if not already present
    local source_line="source \"${dst}\""
    if grep -qF "$source_line" "$rc_file" 2>/dev/null; then
        ok "Already in $rc_file"
    else
        echo -e "\n# Blaze completions" >> "$rc_file"
        echo "$source_line" >> "$rc_file"
        ok "Added to $rc_file (restart shell or run 'source $rc_file')"
    fi
}

# install_zsh: copy _blaze and subcommand files to zsh completion dir
install_zsh() {
    local root_src="$COMPLETIONS_DIR/_blaze"
    local dst_dir="${ZSH_COMPLETION_DIR:-${ZSH_CACHE_DIR:-$HOME/.zsh/completions}}"
    local rc_file="${ZSH_RC:-$HOME/.zshrc}"

    if [[ ! -f "$root_src" ]]; then
        warn "zsh completion file not found: $root_src"
        return 1
    fi

    info "Installing zsh completions..."
    if $DRY_RUN; then
        echo "  Would copy:  $root_src → $dst_dir/_blaze"
        echo "  Would copy:  $COMPLETIONS_DIR/_blaze-* → $dst_dir/"
        echo "  Would add fpath to: $rc_file"
        return 0
    fi

    mkdir -p "$dst_dir"
    cp "$root_src" "$dst_dir/_blaze"

    # Copy subcommand completions (_blaze-bench, _blaze-diff, etc.)
    local count=0
    for f in "$COMPLETIONS_DIR"/_blaze-*; do
        if [[ -f "$f" ]]; then
            cp "$f" "$dst_dir/$(basename "$f")"
            ((count++))
        fi
    done
    ok "Copied root + $count subcommand completions to $dst_dir/"

    # Add fpath to rc file if not already present
    local fpath_line="fpath+=(\"$dst_dir\")"
    if grep -qF "$fpath_line" "$rc_file" 2>/dev/null; then
        ok "fpath entry already in $rc_file"
    else
        echo -e "\n# Blaze completions" >> "$rc_file"
        echo "$fpath_line" >> "$rc_file"
        echo "autoload -U compinit && compinit" >> "$rc_file"
        ok "Added fpath to $rc_file (restart shell or run 'source $rc_file')"
    fi
}

# install_fish: copy blaze.fish to fish completions dir
install_fish() {
    local src="$COMPLETIONS_DIR/blaze.fish"
    local dst_dir="${FISH_COMPLETION_DIR:-$HOME/.config/fish/completions}"
    local dst="$dst_dir/blaze.fish"

    if [[ ! -f "$src" ]]; then
        warn "fish completion file not found: $src"
        return 1
    fi

    info "Installing fish completions..."
    if $DRY_RUN; then
        echo "  Would copy:  $src → $dst"
        return 0
    fi

    mkdir -p "$dst_dir"
    cp "$src" "$dst"
    ok "Copied to $dst"

    # Fish auto-loads completions from ~/.config/fish/completions/
    ok "Fish auto-loads completions — restart fish or run 'exec fish'"
}

# ─── Main ─────────────────────────────────────────────────────────────────
ensure_completions

case "$TARGET_SHELL" in
    all)
        install_bash || true
        install_zsh || true
        install_fish || true
        ;;
    bash)
        install_bash
        ;;
    zsh)
        install_zsh
        ;;
    fish)
        install_fish
        ;;
    *)
        warn "Unsupported shell: $TARGET_SHELL. Use --bash, --zsh, --fish, or --all"
        exit 1
        ;;
esac

echo
ok "Done! Restart your shell or re-source your config for completions to take effect."
