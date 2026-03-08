use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceCapabilities {
    pub live: bool,
    pub finite: bool,
    pub seekable: bool,
    pub reconnectable: bool,
}

