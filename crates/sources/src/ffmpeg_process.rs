//! Universal audio source backed by an `ffmpeg` child process.
//!
//! Spawns `ffmpeg` with the appropriate input flags for any source type
//! (file, HTTP, HLS, RTSP, device) and reads raw PCM (s16le, 16 kHz, mono)
//! from its stdout. Each read produces a [`PCMFrameBatch`].

use bytes::Bytes;
use std::process::Stdio;
use tokio::io::AsyncReadExt;
use tokio::process::{Child, Command};

use domain::{PCMFrameBatch, SourceSpec};

/// Target sample rate for all output.
const SAMPLE_RATE: u32 = 16_000;
/// Mono output.
const CHANNELS: u16 = 1;
/// Bytes per sample (s16le = 2 bytes).
const BYTES_PER_SAMPLE: usize = 2;
/// How many milliseconds of audio per read batch.
const BATCH_DURATION_MS: u64 = 500;
/// Bytes per batch: 16000 samples/s * 2 bytes * 0.5s = 16000.
const BATCH_BYTES: usize = (SAMPLE_RATE as usize) * BYTES_PER_SAMPLE * (BATCH_DURATION_MS as usize) / 1000;

/// An audio source that delegates to an `ffmpeg` child process.
///
/// Works with all source types: files, HTTP URLs, HLS manifests,
/// RTSP streams, and capture devices.
pub struct FfmpegProcessSource {
    child: Option<Child>,
    spec: SourceSpec,
    elapsed_ms: u64,
}

impl FfmpegProcessSource {
    /// Create a source for the given spec. Does not start ffmpeg yet.
    pub fn new(spec: SourceSpec) -> Self {
        Self {
            child: None,
            spec,
            elapsed_ms: 0,
        }
    }

    /// Build the ffmpeg command for this source spec.
    fn build_command(spec: &SourceSpec) -> Command {
        let mut cmd = Command::new("ffmpeg");

        // Common: no banner, overwrite, loglevel error only
        cmd.args(["-hide_banner", "-loglevel", "error", "-y"]);

        // Input-specific flags
        match spec {
            SourceSpec::File { path, .. } => {
                cmd.args(["-i", path]);
            }
            SourceSpec::HttpUrl { url, .. } => {
                cmd.args(["-reconnect", "1", "-reconnect_streamed", "1"]);
                cmd.args(["-i", url]);
            }
            SourceSpec::Rtsp { url, .. } => {
                cmd.args(["-rtsp_transport", "tcp"]);
                cmd.args(["-i", url]);
            }
            SourceSpec::Hls { manifest_url, .. } => {
                cmd.args(["-reconnect", "1", "-reconnect_streamed", "1"]);
                cmd.args(["-i", manifest_url]);
            }
            SourceSpec::Device { device_id, .. } => {
                // ALSA on Linux; adjust for other platforms if needed
                cmd.args(["-f", "alsa", "-i", device_id]);
            }
        }

        // Output: raw PCM s16le, mono, 16 kHz → stdout
        cmd.args([
            "-vn",              // no video
            "-acodec", "pcm_s16le",
            "-ar", "16000",
            "-ac", "1",
            "-f", "s16le",
            "pipe:1",           // write to stdout
        ]);

        cmd.stdin(Stdio::null());
        cmd.stdout(Stdio::piped());
        cmd.stderr(Stdio::piped());

        cmd
    }

    /// Start the ffmpeg process.
    pub fn open(&mut self) -> Result<(), String> {
        let mut cmd = Self::build_command(&self.spec);
        let child = cmd.spawn().map_err(|e| {
            format!("failed to spawn ffmpeg: {e}. Is ffmpeg installed and on PATH?")
        })?;
        tracing::info!(source_uri = %self.spec.source_uri(), "ffmpeg process started");
        self.child = Some(child);
        self.elapsed_ms = 0;
        Ok(())
    }

    /// Read the next batch of PCM data from ffmpeg's stdout.
    ///
    /// Returns `None` at end-of-stream (ffmpeg exited / pipe closed).
    pub async fn read_batch(&mut self) -> Result<Option<PCMFrameBatch>, String> {
        let child = self.child.as_mut().ok_or("ffmpeg process not started")?;
        let stdout = child.stdout.as_mut().ok_or("no stdout handle")?;

        let mut buf = vec![0u8; BATCH_BYTES];
        let mut filled = 0;

        // Read until we have a full batch or EOF
        while filled < BATCH_BYTES {
            match stdout.read(&mut buf[filled..]).await {
                Ok(0) => break, // EOF
                Ok(n) => filled += n,
                Err(e) => return Err(format!("ffmpeg read error: {e}")),
            }
        }

        if filled == 0 {
            return Ok(None);
        }

        // Truncate to even number of bytes (s16le = 2 bytes per sample)
        filled -= filled % BYTES_PER_SAMPLE;
        if filled == 0 {
            return Ok(None);
        }

        buf.truncate(filled);

        let frame_count = filled / BYTES_PER_SAMPLE;
        let duration_ms = (frame_count as u64 * 1000) / SAMPLE_RATE as u64;
        let start_ms = self.elapsed_ms;
        let end_ms = start_ms + duration_ms;
        self.elapsed_ms = end_ms;

        Ok(Some(PCMFrameBatch {
            samples: Bytes::from(buf),
            sample_rate: SAMPLE_RATE,
            channels: CHANNELS,
            sample_format: "s16le".to_string(),
            frame_count,
            start_time_ms: start_ms,
            end_time_ms: end_ms,
        }))
    }

    /// Kill the ffmpeg process and clean up.
    pub async fn close(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.start_kill();
            let _ = child.wait().await;
            tracing::info!(source_uri = %self.spec.source_uri(), "ffmpeg process stopped");
        }
    }
}
