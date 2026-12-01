//! Lab 01-01 — Path → secret put/get
//!
//! **WHY:** Secret stores address secrets by path, not by ad-hoc env dumps.
//! **WORKED EXAMPLE:** in-memory KV put/get by path.
//! **HARD MODE:** Wipe; rebuild store from HashMap alone.
//! DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.

use std::collections::HashMap;

#[derive(Debug, Default)]
pub struct KvStore {
    data: HashMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KvError {
    EmptyPath,
    NotFound,
}

impl KvStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn put(&mut self, path: &str, value: &str) -> Result<(), KvError> {
        if path.trim().is_empty() {
            return Err(KvError::EmptyPath);
        }
        self.data.insert(path.to_string(), value.to_string());
        Ok(())
    }

    pub fn get(&self, path: &str) -> Result<&str, KvError> {
        self.data.get(path).map(String::as_str).ok_or(KvError::NotFound)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn put_get_roundtrip() {
        let mut s = KvStore::new();
        s.put("secret/app/db", "s3cr3t").unwrap();
        assert_eq!(s.get("secret/app/db").unwrap(), "s3cr3t");
    }

    #[test]
    fn missing_path() {
        let s = KvStore::new();
        assert_eq!(s.get("missing"), Err(KvError::NotFound));
    }

    #[test]
    fn empty_path_rejected() {
        let mut s = KvStore::new();
        assert_eq!(s.put("", "x"), Err(KvError::EmptyPath));
    }
}
