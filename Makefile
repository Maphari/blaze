.DEFAULT_GOAL := all

.PHONY: all build build-release check test test-feature clippy fmt \
        audit clean completions man-pages install-completions release \
        pre-commit help

BLAZE_DIR = blaze
CARGO = cargo
CARGO_FLAGS = --manifest-path $(BLAZE_DIR)/Cargo.toml

# ─── Default ──────────────────────────────────────────────────────────────

all: check clippy test

# ─── Build ────────────────────────────────────────────────────────────────

build:              ## Build in debug mode
	$(CARGO) build $(CARGO_FLAGS)

build-release:      ## Build in release mode (optimized)
	$(CARGO) build --release $(CARGO_FLAGS)

check:              ## Check code compiles without producing a binary
	$(CARGO) check $(CARGO_FLAGS)

# ─── Test ─────────────────────────────────────────────────────────────────

test:               ## Run all tests
	$(CARGO) test $(CARGO_FLAGS)

test-feature:       ## Run tests for a specific feature: make test-feature F=du
	$(CARGO) test --test $(F)_tests $(CARGO_FLAGS)

test-name:          ## Run tests matching a name: make test-name N=tree
	$(CARGO) test $(CARGO_FLAGS) -- $(N)

# ─── Lint ─────────────────────────────────────────────────────────────────

clippy:             ## Run clippy linter (zero warnings required)
	$(CARGO) clippy --all-targets $(CARGO_FLAGS) -- -D warnings

fmt:                ## Format code and check formatting
	$(CARGO) fmt $(CARGO_FLAGS) -- --check

fmt-fix:            ## Auto-format all code
	$(CARGO) fmt $(CARGO_FLAGS)

# ─── Security ─────────────────────────────────────────────────────────────

audit:              ## Run cargo-audit to check for dependency vulnerabilities
	cd $(BLAZE_DIR) && $(CARGO) audit

# ─── Artefacts ───────────────────────────────────────────────────────────

completions:        ## Generate shell completion scripts (16 files)
	$(CARGO) run --example gen_completions $(CARGO_FLAGS) ./$(BLAZE_DIR)/completions

man-pages:          ## Generate man pages (10 files)
	$(CARGO) run --example gen_man $(CARGO_FLAGS) ./$(BLAZE_DIR)/man

install-completions:## Install completions for your current shell
	bash $(BLAZE_DIR)/scripts/install-completions.sh

# ─── Release ──────────────────────────────────────────────────────────────

release: build-release test clippy audit completions man-pages
	@echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
	@echo "  ✅ Release checks passed"
	@echo "  Binary: $(BLAZE_DIR)/target/release/blaze"
	@echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"

# ─── Pre-commit ───────────────────────────────────────────────────────────

pre-commit: fmt clippy test audit
	@echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
	@echo "  ✅ All checks passed — ready to commit"
	@echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"

# ─── Clean ────────────────────────────────────────────────────────────────

clean:              ## Clean all build artifacts
	$(CARGO) clean $(CARGO_FLAGS)

clean-all: clean    ## Clean build artifacts + generated files
	rm -rf "$(BLAZE_DIR)/completions/"
	rm -rf "$(BLAZE_DIR)/man/"
	rm -rf "$(BLAZE_DIR)/target/"

# ─── Help ─────────────────────────────────────────────────────────────────

help:               ## Show this help
	@grep -Eh '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | \
		awk 'BEGIN {FS = ":.*?## "}; {printf "  \033[36m%-22s\033[0m %s\n", $$1, $$2}'
	@echo ""
	@echo "Usage examples:"
	@echo "  make test-feature F=du       # Run du tests"
	@echo "  make test-name N=tree         # Run tests matching 'tree'"
	@echo "  make pre-commit               # Run all checks before committing"
	@echo "  make release                  # Full release verification"
