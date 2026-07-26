# syntax=docker/dockerfile:1
# Multi-stage build for blaze CLI tool.
#
# Build:
#   docker build -t blaze .
#
# Run:
#   docker run --rm -v "$PWD:/work" -w /work blaze --help
#   docker run --rm -v "$PWD:/work" -w /work blaze stats .
#   docker run --rm -v "$PWD:/work" -w /work blaze du -d 2

# ─── Build stage ─────────────────────────────────────────────────────────
FROM rust:1.85-slim-bookworm AS builder

RUN apt-get update && apt-get install -y --no-install-recommends \
    pkg-config \
    libgit2-dev \
    libonig-dev \
    cmake \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /build

# Cache dependencies by copying Cargo files first
COPY Cargo.toml Cargo.lock ./
RUN mkdir src/ && echo "fn main() {}" > src/main.rs && \
    mkdir -p examples/ && touch examples/gen_completions.rs examples/gen_man.rs && \
    mkdir -p tests/ && touch tests/integration.rs

RUN cargo build --release 2>/dev/null || true

# Now copy the real source and rebuild (will only recompile changed files)
COPY . .
RUN touch src/main.rs && cargo build --release

# ─── Runtime stage ────────────────────────────────────────────────────────
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /build/target/release/blaze /usr/local/bin/blaze

# Create a non-root user
RUN useradd -m -s /bin/bash blaze
USER blaze

WORKDIR /work

ENTRYPOINT ["/usr/local/bin/blaze"]
CMD ["--help"]
