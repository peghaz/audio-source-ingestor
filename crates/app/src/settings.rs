//! Application configuration loaded from TOML or defaults.

use serde::Deserialize;

/// Runtime settings for the audio-platform server.
#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct Settings {
    /// TCP port the HTTP server listens on.
    #[serde(default = "default_port")]
    pub port: u16,

    /// Target audio chunk duration in milliseconds.
    #[serde(default = "default_chunk_duration_ms")]
    pub chunk_duration_ms: u64,

    /// Media backend to use (`"gstreamer"` or `"ffmpeg"`).
    #[serde(default = "default_backend")]
    pub backend: String,
}

fn default_port() -> u16 {
    8080
}

fn default_chunk_duration_ms() -> u64 {
    5000
}

fn default_backend() -> String {
    "gstreamer".to_string()
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            port: default_port(),
            chunk_duration_ms: default_chunk_duration_ms(),
            backend: default_backend(),
        }
    }
}

impl Settings {
    /// Load settings from a TOML file, or use defaults if no path is given.
    pub fn load(path: Option<&str>) -> anyhow::Result<Self> {
        match path {
            Some(p) => {
                let content = std::fs::read_to_string(p)?;
                let settings: Settings = toml::from_str(&content)?;
                Ok(settings)
            }
            None => Ok(Self::default()),
        }
    }
}
