# ── Stage 1: build ───────────────────────────────────────────────
FROM rust:1.85-bookworm AS builder

# System deps needed by rdkafka (cmake-build), GStreamer and ffmpeg
RUN apt-get update && apt-get install -y --no-install-recommends \
        cmake build-essential pkg-config libssl-dev \
        libgstreamer1.0-dev libgstreamer-plugins-base1.0-dev \
        libglib2.0-dev \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy manifests first for layer caching
COPY Cargo.toml Cargo.lock rust-toolchain.toml ./
COPY crates/ crates/

# Build the release binary
RUN cargo build --release --bin app && \
    strip target/release/app

# ── Stage 2: runtime ────────────────────────────────────────────
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y --no-install-recommends \
        ca-certificates ffmpeg libssl3 \
        gstreamer1.0-tools gstreamer1.0-plugins-base gstreamer1.0-plugins-good \
        gstreamer1.0-plugins-bad gstreamer1.0-plugins-ugly \
        libgstreamer1.0-0 libglib2.0-0 \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/app /usr/local/bin/app
COPY config/ /app/config/

WORKDIR /app

EXPOSE 8080

ENTRYPOINT ["app"]
