#[derive(Debug, thiserror::Error)]
pub enum MediaError {
    #[error("backend error: {0}")]
    Backend(String),

    #[error("decode error: {0}")]
    Decode(String),

    #[error("probe error: {0}")]
    Probe(String),

    #[error("normalizer error: {0}")]
    Normalizer(String),
}

pub type Result<T> = std::result::Result<T, MediaError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_backend() {
        let e = MediaError::Backend("gst init failed".into());
        assert_eq!(e.to_string(), "backend error: gst init failed");
    }

    #[test]
    fn display_decode() {
        let e = MediaError::Decode("corrupt frame".into());
        assert_eq!(e.to_string(), "decode error: corrupt frame");
    }

    #[test]
    fn display_probe() {
        let e = MediaError::Probe("file not found".into());
        assert_eq!(e.to_string(), "probe error: file not found");
    }

    #[test]
    fn display_normalizer() {
        let e = MediaError::Normalizer("clipping".into());
        assert_eq!(e.to_string(), "normalizer error: clipping");
    }
}
