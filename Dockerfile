FROM rust:1.99-bookworm AS builder

RUN apt-get update \
    && apt-get install -y --no-install-recommends build-essential pkg-config \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY Cargo.toml Cargo.lock build.rs ./
COPY src ./src
COPY database ./database
COPY resources ./resources

RUN cargo build --release

FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/target/release/Parsun-Api-Rust /usr/local/bin/parsun-api-rust

ENV APP_ENV=local
ENV APP_URL=http://0.0.0.0:8080
ENV LOG_CHANNEL=stderr
ENV SERVER_HOST=0.0.0.0

EXPOSE 8080

CMD ["sh", "-c", "export SERVER_PORT=\"${SERVER_PORT:-${PORT:-8080}}\"; parsun-api-rust migrate --force --no-interaction && exec parsun-api-rust"]
