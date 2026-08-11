# syntax=docker/dockerfile:1

# ---------- Builder ----------
FROM rust:1-slim-bookworm AS builder

RUN apt-get update && apt-get install -y --no-install-recommends \
        pkg-config libssl-dev build-essential \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

ARG BIN=brain-web
ENV BIN=$BIN

COPY Cargo.toml Cargo.lock ./
COPY crates/ ./crates/
COPY migrations/ ./migrations/

RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release -p "$BIN" \
    && cp target/release/"$BIN" /app/bin

# ---------- Runtime ----------
FROM debian:bookworm-slim AS runtime

RUN apt-get update && apt-get install -y --no-install-recommends \
        ca-certificates libssl3 util-linux \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd --system appuser && useradd --system --gid appuser --uid 10001 appuser

ARG BIN=brain-web
ENV BIN=$BIN

WORKDIR /app

COPY --from=builder /app/bin /app/brain
COPY config/ ./config/
COPY docker/entrypoint.sh /usr/local/bin/docker-entrypoint
RUN chmod +x /usr/local/bin/docker-entrypoint \
    && mkdir -p data && chown -R appuser:appuser /app

ENV APP_HOST=0.0.0.0
EXPOSE 8080
ENTRYPOINT ["/usr/local/bin/docker-entrypoint"]
