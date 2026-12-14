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
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/target/release/subhub /usr/local/bin/subhub

EXPOSE 3000

# Persisted volume mount point for config and user data (see docker-compose.yml).
CMD ["subhub", "--port", "3000", "--config-dir", "/app/data"]