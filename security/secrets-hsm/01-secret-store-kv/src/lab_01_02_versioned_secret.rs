//! Lab 01-02 — Versioned secret history
//!
//! **WHY:** Versioning enables safe rotation and rollback without overwrite loss.
//! **WORKED EXAMPLE:** each put increments version; get by version or latest.
//! **HARD MODE:** Wipe; rebuild VersionedKv from Vec history alone.
//! DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionedValue {
    pub version: u64,
    pub value: String,
}

#[derive(Debug, Default)]
pub struct VersionedKv {
    // path -> versions (index 0 unused; version numbers start at 1)
    data: HashMap<String, Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VerError {
    EmptyPath,
    NotFound,
    BadVersion,
}

impl VersionedKv {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn put(&mut self, path: &str, value: &str) -> Result<u64, VerError> {
        if path.trim().is_empty() {
            return Err(VerError::EmptyPath);
        }
        let entry = self.data.entry(path.to_string()).or_default();
        entry.push(value.to_string());
        Ok(entry.len() as u64)
    }

    pub fn get_latest(&self, path: &str) -> Result<VersionedValue, VerError> {
        let versions = self.data.get(path).ok_or(VerError::NotFound)?;
        let version = versions.len() as u64;
        let value = versions.last().cloned().ok_or(VerError::NotFound)?;
        Ok(VersionedValue { version, value })
    }

    pub fn get_version(&self, path: &str, version: u64) -> Result<VersionedValue, VerError> {
        if version == 0 {
            return Err(VerError::BadVersion);
        }
        let versions = self.data.get(path).ok_or(VerError::NotFound)?;
        let idx = (version as usize).checked_sub(1).ok_or(VerError::BadVersion)?;
        let value = versions.get(idx).cloned().ok_or(VerError::BadVersion)?;
        Ok(VersionedValue { version, value })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_increment() {
        let mut kv = VersionedKv::new();
        assert_eq!(kv.put("secret/x", "v1").unwrap(), 1);
        assert_eq!(kv.put("secret/x", "v2").unwrap(), 2);
        let latest = kv.get_latest("secret/x").unwrap();
        assert_eq!(latest.version, 2);
        assert_eq!(latest.value, "v2");
        assert_eq!(kv.get_version("secret/x", 1).unwrap().value, "v1");
    }

    #[test]
    fn bad_version() {
        let mut kv = VersionedKv::new();
        kv.put("secret/x", "v1").unwrap();
        assert_eq!(kv.get_version("secret/x", 0), Err(VerError::BadVersion));
        assert_eq!(kv.get_version("secret/x", 9), Err(VerError::BadVersion));
    }
}
