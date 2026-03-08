use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SessionId(pub String);

impl SessionId {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for SessionId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn new_creates_session_id() {
        let id = SessionId::new("abc-123");
        assert_eq!(id.as_str(), "abc-123");
    }

    #[test]
    fn new_accepts_string() {
        let id = SessionId::new(String::from("owned"));
        assert_eq!(id.as_str(), "owned");
    }

    #[test]
    fn display_formats_inner_value() {
        let id = SessionId::new("sess-42");
        assert_eq!(format!("{id}"), "sess-42");
    }

    #[test]
    fn equality() {
        let a = SessionId::new("x");
        let b = SessionId::new("x");
        let c = SessionId::new("y");
        assert_eq!(a, b);
        assert_ne!(a, c);
    }

    #[test]
    fn hash_usable_in_set() {
        let mut set = HashSet::new();
        set.insert(SessionId::new("a"));
        set.insert(SessionId::new("a"));
        set.insert(SessionId::new("b"));
        assert_eq!(set.len(), 2);
    }

    #[test]
    fn clone_produces_equal_value() {
        let id = SessionId::new("clone-me");
        let cloned = id.clone();
        assert_eq!(id, cloned);
    }

    #[test]
    fn serde_roundtrip() {
        let id = SessionId::new("sess-1");
        let json = serde_json::to_string(&id).unwrap();
        let back: SessionId = serde_json::from_str(&json).unwrap();
        assert_eq!(id, back);
    }
}
