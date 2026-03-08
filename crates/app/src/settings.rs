use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct Settings {
    #[serde(default = "default_port")]
    pub port: u16,

    #[serde(default = "default_chunk_duration_ms")]
    pub chunk_duration_ms: u64,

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
