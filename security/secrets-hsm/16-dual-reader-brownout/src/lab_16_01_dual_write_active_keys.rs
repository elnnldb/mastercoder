//! Lab 16-01 — Dual-write active keys (old+new)
//!
//! **WHY:** Writers must seal to both keys during brownout so lagging readers still verify.
//! **WORKED EXAMPLE:** DualWriteStore keeps ciphertext under old and new key ids.
//! **HARD MODE:** Wipe; rebuild `dual_write` / `active_key_ids`.
//! DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DualWriteStore {
    pub old_key_id: String,
    pub new_key_id: String,
    /// path → (key_id → opaque ciphertext sketch)
    sealed: BTreeMap<String, BTreeMap<String, String>>,
}

impl DualWriteStore {
    pub fn new(old_key_id: impl Into<String>, new_key_id: impl Into<String>) -> Self {
        Self {
            old_key_id: old_key_id.into(),
            new_key_id: new_key_id.into(),
            sealed: BTreeMap::new(),
        }
    }

    pub fn active_key_ids(&self) -> Vec<&str> {
        vec![self.new_key_id.as_str(), self.old_key_id.as_str()]
    }

    /// Seal plaintext under both active keys (sketch: ciphertext = key_id|plain).
    pub fn dual_write(&mut self, path: impl Into<String>, plaintext: &str) {
        let path = path.into();
        let mut by_key = BTreeMap::new();
        for kid in self.active_key_ids() {
            by_key.insert(kid.to_string(), format!("{kid}|{plaintext}"));
        }
        self.sealed.insert(path, by_key);
    }

    pub fn ciphertext_for(&self, path: &str, key_id: &str) -> Option<&str> {
        self.sealed.get(path)?.get(key_id).map(String::as_str)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dual_write_both_keys() {
        let mut s = DualWriteStore::new("k-old", "k-new");
        assert_eq!(s.active_key_ids(), vec!["k-new", "k-old"]);
        s.dual_write("secret/db", "pw");
        assert_eq!(s.ciphertext_for("secret/db", "k-old"), Some("k-old|pw"));
        assert_eq!(s.ciphertext_for("secret/db", "k-new"), Some("k-new|pw"));
    }
}
