//! Lab 09-01 — Credential id → public key handle map
//!
//! **WHY:** Assertions are verified against the stored public key for that credential id.
//! **WORKED EXAMPLE:** Insert / lookup / remove in CredStore.
//! **HARD MODE:** Wipe; rebuild CredStore.
//! DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.

use std::collections::HashMap;

#[derive(Debug, Default)]
pub struct CredStore {
    map: HashMap<String, String>,
}

impl CredStore {
    pub fn insert(&mut self, credential_id: &str, public_key_handle: &str) -> Result<(), &'static str> {
        if credential_id.trim().is_empty() || public_key_handle.trim().is_empty() {
            return Err("empty");
        }
        if self.map.contains_key(credential_id) {
            return Err("already_exists");
        }
        self.map
            .insert(credential_id.to_string(), public_key_handle.to_string());
        Ok(())
    }

    pub fn lookup(&self, credential_id: &str) -> Option<&str> {
        self.map.get(credential_id).map(|s| s.as_str())
    }

    pub fn remove(&mut self, credential_id: &str) -> bool {
        self.map.remove(credential_id).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_lookup_remove() {
        let mut s = CredStore::default();
        s.insert("cred-1", "pk-1").unwrap();
        assert_eq!(s.lookup("cred-1"), Some("pk-1"));
        assert!(s.insert("cred-1", "pk-x").is_err());
        assert!(s.remove("cred-1"));
        assert_eq!(s.lookup("cred-1"), None);
    }
}
