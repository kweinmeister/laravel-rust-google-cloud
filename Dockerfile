# syntax=docker/dockerfile:1

FROM rust:1.100-slim AS builder

WORKDIR /app

COPY Cargo.toml Cargo.lock build.rs ./
COPY database ./database
COPY src ./src

ENV CARGO_PROFILE_RELEASE_OPT_LEVEL=1
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=cache,target=/app/target \
    cargo build --release --locked --jobs 8 && \
    cp /app/target/release/laravel-rust-google-cloud /usr/local/bin/laravel-rust-google-cloud

FROM debian:trixie-slim AS runtime

RUN --mount=type=cache,target=/var/cache/apt,sharing=locked \
    --mount=type=cache,target=/var/lib/apt,sharing=locked \
    apt-get update && apt-get install -y --no-install-recommends ca-certificates

RUN groupadd --system --gid 1001 appgroup && \
    useradd --system --uid 1001 --gid appgroup --create-home appuser && \
    mkdir -p /app && chown 1001:1001 /app

WORKDIR /app
COPY --link --from=builder --chown=1001:1001 /usr/local/bin/laravel-rust-google-cloud /usr/local/bin/laravel-rust-google-cloud

USER appuser

ENV APP_ENV=production \
    APP_DEBUG=false \
    PORT=8080
EXPOSE 8080

CMD ["sh", "-c", "exec laravel-rust-google-cloud serve --host 0.0.0.0 --port ${PORT:-8080}"]
