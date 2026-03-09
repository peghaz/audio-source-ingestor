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
  - [Processing Pipeline \& Output](#processing-pipeline--output)
    - [AudioChunk — the unit of output](#audiochunk--the-unit-of-output)
    - [Built-in consumers](#built-in-consumers)
    - [Extending with custom consumers](#extending-with-custom-consumers)
    - [Example: integrating a Whisper ASR model](#example-integrating-a-whisper-asr-model)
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

## Processing Pipeline & Output

When a session is running, audio flows through four stages before reaching downstream consumers:

```text
Audio Source
    │
    ▼
EncodedPacket          Compressed frames (AAC, Opus, MP3, …)
    │                  with optional PTS timestamps
    ▼  ── decode ──
PCMFrameBatch          Raw PCM samples at a known sample rate,
    │                  channel count, and format (e.g. s16le, 16 kHz, mono)
    ▼  ── chunk ───
AudioChunk             Fixed-duration PCM segment (default 5 s)
    │                  with a sequence number, time range, and chunk ID
    ▼  ── fan-out ─
Consumers              Each registered consumer receives every chunk
```

### AudioChunk — the unit of output

Each `AudioChunk` produced by the chunking stage contains:

| Field | Type | Description |
|---|---|---|
| `chunk_id` | `String` | Unique identifier (e.g. `"chunk-42"`) |
| `samples` | `Bytes` | Raw PCM sample data |
| `sample_rate` | `u32` | Sample rate in Hz (default 16 000) |
| `channels` | `u16` | Channel count (default 1 — mono) |
| `sample_format` | `String` | Sample format (e.g. `"s16le"`) |
| `start_time_ms` | `u64` | Start timestamp relative to stream start |
| `end_time_ms` | `u64` | End timestamp relative to stream start |
| `sequence_no` | `u64` | Monotonically increasing counter per session |

The chunk duration is controlled by the `chunk_duration_ms` configuration setting (default 5 000 ms). A partial chunk is flushed at end-of-stream or when the session is stopped.

### Built-in consumers

The processing pipeline fans out each `AudioChunk` to every registered consumer in parallel. The platform ships with these consumer stubs:

| Consumer | Description |
|---|---|
| **ASR** (`AsrEngine`) | Automatic speech recognition — converts audio chunks into text transcripts |
| **Translation** (`TranslationEngine`) | Translates recognized text into target languages |
| **Summarization** (`SummarizationEngine`) | Produces concise summaries from transcribed/translated text |
| **Feature Extraction** (`FeatureExtractionEngine`) | Extracts audio features (MFCCs, spectrograms, embeddings) for ML pipelines |
| **Signal Processing** (`SignalProcessingEngine`) | Applies audio-level transforms (noise reduction, gain, filtering) |
| **Logging** (`LoggingConsumer`) | Logs chunk metadata via `tracing` — useful for debugging |

### Extending with custom consumers

Any type implementing the `AudioChunkConsumer` trait can be plugged into the pipeline:

```rust
#[async_trait]
pub trait AudioChunkConsumer: Send + Sync {
    async fn consume(&self, chunk: AudioChunk) -> Result<()>;
}
```

Register consumers when constructing the `ProcessingPipeline`:

```rust
let pipeline = ProcessingPipeline::new(vec![
    Box::new(AsrEngine),
    Box::new(TranslationEngine),
    Box::new(MyCustomConsumer::new()),
]);
```

Each chunk is dispatched to every consumer in sequence. If a consumer returns an error, the pipeline short-circuits and the session transitions to `FAILED`.

### Example: integrating a Whisper ASR model

Below is a realistic consumer that feeds each `AudioChunk` into an OpenAI Whisper model (via the [whisper-rs](https://github.com/tazz4843/whisper-rs) bindings) and emits transcripts:

```rust
use async_trait::async_trait;
use domain::AudioChunk;
use pipeline::{AudioChunkConsumer, Result, PipelineError};
use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};
use std::sync::Arc;

/// A consumer that runs Whisper inference on every incoming audio chunk.
pub struct WhisperConsumer {
    ctx: Arc<WhisperContext>,
}

impl WhisperConsumer {
    /// Load a Whisper model from disk.
    ///
    /// `model_path` should point to a GGML model file, e.g.
    /// `"models/ggml-base.bin"`.
    pub fn new(model_path: &str) -> Self {
        let ctx = WhisperContext::new_with_params(
            model_path,
            WhisperContextParameters::default(),
        )
        .expect("failed to load whisper model");
        Self { ctx: Arc::new(ctx) }
    }
}

#[async_trait]
impl AudioChunkConsumer for WhisperConsumer {
    async fn consume(&self, chunk: AudioChunk) -> Result<()> {
        let ctx = Arc::clone(&self.ctx);
        let samples = chunk.samples.clone();
        let sample_rate = chunk.sample_rate;
        let chunk_id = chunk.chunk_id.clone();

        // Run inference on a blocking thread so we don't stall the async runtime.
        let transcript = tokio::task::spawn_blocking(move || -> std::result::Result<String, String> {
            // Convert raw s16le bytes → f32 samples normalised to [-1, 1].
            let pcm_i16: Vec<i16> = samples
                .chunks_exact(2)
                .map(|pair| i16::from_le_bytes([pair[0], pair[1]]))
                .collect();
            let pcm_f32: Vec<f32> = pcm_i16
                .iter()
                .map(|&s| s as f32 / i16::MAX as f32)
                .collect();

            // If the source is not 16 kHz Whisper will resample internally,
            // but our default pipeline already normalises to 16 kHz.
            let _ = sample_rate; // 16_000

            let mut state = ctx.create_state().map_err(|e| e.to_string())?;
            let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
            params.set_language(Some("en"));
            params.set_print_progress(false);

            state
                .full(params, &pcm_f32)
                .map_err(|e| e.to_string())?;

            let mut text = String::new();
            let n = state.full_n_segments().map_err(|e| e.to_string())?;
            for i in 0..n {
                text.push_str(
                    &state.full_get_segment_text(i).map_err(|e| e.to_string())?,
                );
            }
            Ok(text)
        })
        .await
        .map_err(|e| PipelineError::Consumer(e.to_string()))?
        .map_err(PipelineError::Consumer)?;

        tracing::info!(%chunk_id, %transcript, "whisper transcription complete");
        Ok(())
    }
}
```

**Wire it up** when you build the pipeline:

```rust
let whisper = WhisperConsumer::new("models/ggml-base.bin");

let pipeline = ProcessingPipeline::new(vec![
    Box::new(whisper),          // real ASR
    Box::new(LoggingConsumer),  // also log every chunk
]);
```

Because the platform already delivers normalised 16 kHz mono s16le chunks, the consumer only needs to convert the PCM bytes to `f32` and call the model — no resampling or channel mixing required.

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
