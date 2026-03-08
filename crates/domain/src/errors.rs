#[derive(Debug, thiserror::Error)]
pub enum DomainError {
    #[error("unsupported source type: {0}")]
    UnsupportedSourceType(String),

    #[error("source is not open")]
    SourceNotOpen,

    #[error("end of stream")]
    EndOfStream,

    #[error("internal error: {0}")]
    Internal(String),
}

pub type Result<T> = std::result::Result<T, DomainError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_unsupported_source_type() {
        let e = DomainError::UnsupportedSourceType("foobar".into());
        assert_eq!(e.to_string(), "unsupported source type: foobar");
    }

    #[test]
    fn display_source_not_open() {
        let e = DomainError::SourceNotOpen;
        assert_eq!(e.to_string(), "source is not open");
    }

    #[test]
    fn display_end_of_stream() {
        let e = DomainError::EndOfStream;
        assert_eq!(e.to_string(), "end of stream");
    }

    #[test]
    fn display_internal() {
        let e = DomainError::Internal("disk full".into());
        assert_eq!(e.to_string(), "internal error: disk full");
    }

    #[test]
    fn result_type_alias_works() {
        let ok: Result<u32> = Ok(42);
        assert!(ok.is_ok());

        let err: Result<u32> = Err(DomainError::EndOfStream);
        assert!(err.is_err());
    }
}
