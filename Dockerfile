# Stage 1: Build the Leptos/WASM frontend and pre-compress static assets
FROM rust:1-slim-bookworm AS frontend-builder

RUN apt-get update \
    && apt-get install -y --no-install-recommends brotli \
    && rm -rf /var/lib/apt/lists/*

RUN rustup target add wasm32-unknown-unknown \
    && cargo install --locked trunk

WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY engine ./engine
COPY parser ./parser
COPY frontend ./frontend
COPY server ./server

WORKDIR /app/frontend
RUN --mount=type=cache,target=/usr/local/cargo/registry,sharing=locked \
    --mount=type=cache,target=/usr/local/cargo/git,sharing=locked \
    --mount=type=cache,id=target-frontend,target=/app/target \
    CARGO_PROFILE_RELEASE_OPT_LEVEL=z \
    CARGO_PROFILE_RELEASE_LTO=true \
    CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1 \
    CARGO_PROFILE_RELEASE_PANIC=abort \
    trunk build --release

RUN find /app/frontend/dist -type f \( -name '*.wasm' -o -name '*.js' -o -name '*.css' -o -name '*.html' \) \
    -exec gzip -k -f -9 {} + \
    -exec brotli -k -f -q 11 {} +

# Stage 2: Build the Axum server binary
FROM rust:1-slim-bookworm AS server-builder

WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY engine ./engine
COPY parser ./parser
COPY frontend ./frontend
COPY server ./server

RUN --mount=type=cache,target=/usr/local/cargo/registry,sharing=locked \
    --mount=type=cache,target=/usr/local/cargo/git,sharing=locked \
    --mount=type=cache,id=target-server,target=/app/target \
    cargo build --release --locked -p server \
    && cp /app/target/release/server /usr/local/bin/server

# Stage 3: Minimal runtime image
FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends curl ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --user-group --no-create-home --shell /usr/sbin/nologin appuser

WORKDIR /app

COPY --from=server-builder /usr/local/bin/server /usr/local/bin/server
COPY --from=frontend-builder /app/frontend/dist ./frontend/dist
COPY data ./data

USER appuser

ENV BIND_ADDR=0.0.0.0:3000

EXPOSE 3000

HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
    CMD curl -fsS http://127.0.0.1:3000/api/health || exit 1

CMD ["server"]