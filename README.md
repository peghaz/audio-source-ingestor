# Audio Processing Platform

A multi-source audio ingestion and processing platform built with **Rust**, **Tokio**, and **GStreamer** (with an optional FFmpeg backend). Supports real-time and file-based audio sources, chunked processing, and a fan-out pipeline for downstream consumers such as ASR, translation, and summarization.

## Table of Contents

- [Audio Processing Platform](#audio-processing-platform)
  - [Table of Contents](#table-of-contents)
  - [Architecture](#architecture)
  - [Prerequisites](#prerequisites)
  - [Building](#building)
  - [Running](#running)
    - [Quick start](#quick-start)
    - [With options](#with-options)
    - [Using the dev script](#using-the-dev-script)
  - [Configuration](#configuration)
  - [API Reference](#api-reference)
    - [Health Check](#health-check)
    - [Submit Source](#submit-source)
    - [Start Session](#start-session)
    - [Stop Session](#stop-session)
    - [Get Session Status](#get-session-status)
    - [Full Lifecycle Example](#full-lifecycle-example)
  - [Swagger UI](#swagger-ui)
  - [Source Types](#source-types)
    - [`file` — Local audio file](#file--local-audio-file)
    - [`http_url` — HTTP(S) audio resource](#http_url--https-audio-resource)
    - [`rtsp` — Live RTSP stream](#rtsp--live-rtsp-stream)
    - [`hls` — HTTP Live Streaming manifest](#hls--http-live-streaming-manifest)
    - [`device` — Local audio capture device](#device--local-audio-capture-device)
    - [Source capabilities](#source-capabilities)
  - [Session Lifecycle](#session-lifecycle)
  - [Project Structure](#project-structure)
  - [Development](#development)
    - [Run tests](#run-tests)
    - [Lint](#lint)
    - [Generate documentation](#generate-documentation)
    - [Environment variables](#environment-variables)
  - [Docker](#docker)
  - [License](#license)

---

## Architecture

```text
┌─────────────┐     ┌──────────────┐     ┌──────────┐     ┌──────────┐
│ HTTP API    │────▶│ Orchestration│────▶│ Chunking │────▶│ Pipeline │
│ (Axum)      │     │ (Sessions)   │     │ (Assembl)│     │ (Fan-out)│
└─────────────┘     └──────┬───────┘     └──────────┘     └────┬─────┘
                           │                                    │
                    ┌──────▼───────┐                     ┌──────▼──────┐
                    │   Sources    │                     │  Consumers  │
                    │ (Adapters)   │                     │ ASR / NLP / │
                    └──────┬───────┘                     │ Translation │
                           │                             └─────────────┘
                    ┌──────▼───────┐
                    │  Media Core  │
                    │ (GStreamer / │
                    │   FFmpeg)    │
                    └──────────────┘
```

Audio flows through the system as:
**Source → EncodedPacket → (decode) → PCMFrameBatch → (chunk) → AudioChunk → Consumers**

See [docs/Structure.md](docs/Structure.md) and [docs/Details.md](docs/Details.md) for in-depth design documentation.

## Prerequisites

**Rust toolchain** (stable):

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

The repository includes a `rust-toolchain.toml` that pins the stable channel with `rustfmt` and `clippy`.

**GStreamer development libraries** (primary backend):

| OS | Command |
|---|---|
| Debian / Ubuntu | `sudo apt install libgstreamer1.0-dev libgstreamer-plugins-base1.0-dev` |
| Fedora | `sudo dnf install gstreamer1-devel gstreamer1-plugins-base-devel` |
| Arch | `sudo pacman -S gstreamer gst-plugins-base` |

**FFmpeg development libraries** (optional secondary backend):

| OS | Command |
|---|---|
| Debian / Ubuntu | `sudo apt install libavutil-dev libavformat-dev libavcodec-dev libswresample-dev` |
| Fedora | `sudo dnf install ffmpeg-free-devel` |
| Arch | `sudo pacman -S ffmpeg` |

> **Note:** The workspace `default-members` excludes `media-gstreamer` and `media-ffmpeg` so that `cargo build`, `cargo test`, and `cargo clippy` work without system libraries installed. To build those crates, run the command with `--workspace`.

## Building

```bash
# Build default crates (no system lib deps required)
cargo build

# Build the full workspace (requires GStreamer + FFmpeg system libs)
cargo build --workspace

# Release build
cargo build --release --bin app
```

## Running

### Quick start

```bash
cargo run --bin app
```

The server starts on `http://localhost:8080` with default settings.

### With options

```bash
# Custom port
cargo run --bin app -- --port 3000

# With a configuration file
cargo run --bin app -- --config config/dev.toml

# With debug logging
RUST_LOG=debug cargo run --bin app
```

### Using the dev script

```bash
./scripts/dev.sh
```

This starts the server on port 3000 with `RUST_LOG=debug`.

## Configuration

Configuration is loaded from a TOML file passed via `--config`, or falls back to built-in defaults.

| Key | Type | Default | Description |
|---|---|---|---|
| `port` | `u16` | `8080` | TCP port the HTTP server listens on |
| `chunk_duration_ms` | `u64` | `5000` | Target audio chunk duration in milliseconds |
| `backend` | `String` | `"gstreamer"` | Media backend (`"gstreamer"` or `"ffmpeg"`) |

Example `config/default.toml`:

```toml
port = 8080
chunk_duration_ms = 5000
backend = "gstreamer"
```

Profiles are available under `config/`:
- `default.toml` — production defaults
- `dev.toml` — development (port 3000, 2s chunks)
- `prod.toml` — production

## API Reference

All endpoints accept and return JSON. The base URL defaults to `http://localhost:8080`.

### Health Check

Check that the service is running.

```
GET /health
```

**Response** `200 OK`:

```json
{
  "status": "ok"
}
```

---

### Submit Source

Submit an audio source specification to create a new ingestion session.

```
POST /sources
Content-Type: application/json
```

**Request body:**

```json
{
  "spec": {
    "type": "file",
    "source_id": "recording-001",
    "path": "/data/audio/meeting.wav"
  }
}
```

**Response** `201 Created`:

```json
{
  "session_id": "session-1"
}
```

See [Source Types](#source-types) for all supported `spec` variants.

---

### Start Session

Start audio ingestion for a previously created session.

```
POST /sessions/{session_id}/start
```

**Path parameters:**

| Name | Type | Description |
|---|---|---|
| `session_id` | `string` | Session identifier returned by `POST /sources` |

**Response** `200 OK` — Session started successfully.

**Response** `404 Not Found` — No session with that ID exists.

---

### Stop Session

Gracefully stop an active ingestion session.

```
POST /sessions/{session_id}/stop
```

**Path parameters:**

| Name | Type | Description |
|---|---|---|
| `session_id` | `string` | Session identifier |

**Response** `200 OK` — Session stopped successfully.

**Response** `404 Not Found` — No session with that ID exists.

---

### Get Session Status

Query the current state of a session.

```
GET /sessions/{session_id}
```

**Path parameters:**

| Name | Type | Description |
|---|---|---|
| `session_id` | `string` | Session identifier |

**Response** `200 OK`:

```json
{
  "session_id": "session-1",
  "state": "RUNNING",
  "source_summary": "File",
  "error_message": null
}
```

**Response** `404 Not Found` — No session with that ID exists.

**`state` values:** `CREATED`, `STARTING`, `RUNNING`, `STOPPING`, `STOPPED`, `FAILED`

---

### Full Lifecycle Example

```bash
# 1. Submit a source
curl -s -X POST http://localhost:8080/sources \
  -H "Content-Type: application/json" \
  -d '{
    "spec": {
      "type": "http_url",
      "source_id": "stream-1",
      "url": "https://example.com/audio.mp3"
    }
  }'
# → {"session_id":"session-1"}

# 2. Start the session
curl -s -X POST http://localhost:8080/sessions/session-1/start
# → 200 OK

# 3. Check status
curl -s http://localhost:8080/sessions/session-1
# → {"session_id":"session-1","state":"RUNNING","source_summary":"HttpUrl","error_message":null}

# 4. Stop when done
curl -s -X POST http://localhost:8080/sessions/session-1/stop
# → 200 OK
```

## Swagger UI

Interactive API documentation is served at:

```
http://localhost:8080/docs
```

The raw OpenAPI 3.0 JSON specification is available at:

```
http://localhost:8080/api-docs/openapi.json
```

## Source Types

The `spec` field in `POST /sources` is a tagged JSON object. The `type` discriminator selects the variant:

### `file` — Local audio file

```json
{
  "type": "file",
  "source_id": "s1",
  "path": "/data/audio.wav"
}
```

### `http_url` — HTTP(S) audio resource

```json
{
  "type": "http_url",
  "source_id": "s2",
  "url": "https://example.com/audio.mp3"
}
```

### `rtsp` — Live RTSP stream

```json
{
  "type": "rtsp",
  "source_id": "s3",
  "url": "rtsp://camera.local:554/audio"
}
```

### `hls` — HTTP Live Streaming manifest

```json
{
  "type": "hls",
  "source_id": "s4",
  "manifest_url": "https://example.com/stream.m3u8"
}
```

### `device` — Local audio capture device

```json
{
  "type": "device",
  "source_id": "s5",
  "device_id": "hw:0,0"
}
```

### Source capabilities

| Type | Live | Finite | Seekable | Reconnectable |
|---|:---:|:---:|:---:|:---:|
| `file` | | ✓ | ✓ | |
| `http_url` | | ✓ | | ✓ |
| `rtsp` | ✓ | | | ✓ |
| `hls` | | ✓ | | ✓ |
| `device` | ✓ | | | |

## Session Lifecycle

Sessions follow this state machine:

```text
Created → Starting → Running → Stopping → Stopped
    \         \         \         \
     └─────────└─────────└─────────└──→ Failed
```

| State | Description |
|---|---|
| `CREATED` | Session registered, not yet started |
| `STARTING` | Ingestion worker is initializing |
| `RUNNING` | Actively reading and processing audio |
| `STOPPING` | Gracefully shutting down |
| `STOPPED` | Ingestion complete |
| `FAILED` | Unrecoverable error (see `error_message`) |

## Project Structure

```text
AudioProcessing/
├── Cargo.toml              # Workspace root
├── rust-toolchain.toml     # Pins stable Rust with rustfmt + clippy
├── config/                 # TOML configuration profiles
│   ├── default.toml
│   ├── dev.toml
│   └── prod.toml
├── scripts/                # Development helper scripts
│   ├── dev.sh              # Start dev server (port 3000, debug logs)
│   ├── test.sh             # Run full test suite
│   ├── lint.sh             # cargo fmt --check + clippy
│   └── render-puml.sh      # Render PlantUML diagrams
├── deploy/
│   └── docker/
│       ├── Dockerfile.app
│       └── Dockerfile.worker
├── docs/                   # Architecture & design documentation
│   ├── Structure.md
│   ├── Details.md
│   ├── audio_architecture_classes.puml
│   └── audio_runtime_sequence.puml
├── tests/                  # Workspace-level integration tests
└── crates/
    ├── domain/             # Core types: AudioChunk, SourceSpec, SessionState, errors
    ├── media-core/         # Backend traits: MediaBackend, Decoder, MediaProbe
    ├── media-gstreamer/    # GStreamer backend implementation
    ├── media-ffmpeg/       # FFmpeg backend implementation
    ├── sources/            # Source adapters, factory, health, reconnection
    ├── chunking/           # PCM frame → AudioChunk assembly, jitter buffer
    ├── pipeline/           # Fan-out processing: ASR, translation, summarization
    ├── orchestration/      # Session manager, workers, scheduler, shutdown
    ├── observability/      # Tracing init, structured logging, metrics
    ├── api/                # Axum HTTP handlers, DTOs, OpenAPI/Swagger
    └── app/                # Binary entry point, CLI, config, DI wiring
```

## Development

### Run tests

```bash
# Default members only (no system lib deps)
cargo test --tests

# Full workspace (requires GStreamer + FFmpeg libs)
cargo test --workspace --tests

# Via script
./scripts/test.sh
```

### Lint

```bash
cargo fmt --all -- --check
cargo clippy --workspace -- -D warnings

# Via script
./scripts/lint.sh
```

### Generate documentation

```bash
cargo doc --workspace --no-deps --open
```

### Environment variables

| Variable | Description |
|---|---|
| `RUST_LOG` | Tracing filter directives (e.g. `debug`, `info`, `api=trace`) |

## Docker

Build and run with the provided Dockerfile:

```bash
docker build -f deploy/docker/Dockerfile.app -t audio-platform .
docker run -p 8080:8080 audio-platform
```

The image includes GStreamer runtime libraries. Pass CLI flags after the image name:

```bash
docker run -p 3000:3000 audio-platform --port 3000
```

## License

Licensed under either of:

- [MIT License](https://opensource.org/licenses/MIT)
- [Apache License, Version 2.0](https://www.apache.org/licenses/LICENSE-2.0)

at your option.
