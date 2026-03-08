FROM rust:1.85 AS builder

WORKDIR /app
COPY . .

RUN apt-get update && apt-get install -y \
    libgstreamer1.0-dev \
    libgstreamer-plugins-base1.0-dev \
    && rm -rf /var/lib/apt/lists/*

RUN cargo build --release --bin app

FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y \
    libgstreamer1.0-0 \
    gstreamer1.0-plugins-base \
    gstreamer1.0-plugins-good \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/app /usr/local/bin/audio-platform

EXPOSE 8080
ENTRYPOINT ["audio-platform"]
