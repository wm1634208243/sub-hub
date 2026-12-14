# Build the Rust binary
FROM rust:1.88-bookworm AS builder
WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY public ./public

RUN cargo build --release --locked

# Minimal runtime image
FROM debian:bookworm-slim

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/target/release/subhub /usr/local/bin/subhub

EXPOSE 3000

HEALTHCHECK --interval=30s --timeout=5s --start-period=20s --retries=3 \
  CMD curl -fsS http://127.0.0.1:3000/readyz || exit 1

# Run as root so mounted ./data volumes with host-owned permissions remain writable.
# Non-root USER was intentionally not enabled to preserve existing compose deployments.
CMD ["subhub", "--port", "3000", "--config-dir", "/app/data"]