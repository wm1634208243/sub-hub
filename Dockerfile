FROM rust:1.88-bookworm AS builder

WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY public ./public
RUN cargo build --release --locked

FROM debian:bookworm-slim

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --create-home subhub \
    && install -d -m 0700 -o subhub -g subhub /app/config

WORKDIR /app
COPY --from=builder /src/target/release/subhub /usr/local/bin/subhub

USER subhub
EXPOSE 3000
VOLUME ["/app/config"]

HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
  CMD curl --fail --silent --show-error http://127.0.0.1:3000/readyz || exit 1

ENTRYPOINT ["/usr/local/bin/subhub"]
CMD ["--host", "0.0.0.0", "--port", "3000", "--config-dir", "/app/config"]
