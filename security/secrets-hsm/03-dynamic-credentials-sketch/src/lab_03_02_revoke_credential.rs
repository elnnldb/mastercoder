//! Lab 03-02 — Revoke credential
//!
//! **WHY:** Revocation must immediately invalidate even unexpired creds.
//! **WORKED EXAMPLE:** revoke sets flag; is_usable becomes false.
//! **HARD MODE:** Wipe; rebuild revoke registry from HashSet alone.
//! DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.

use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cred {
    pub id: String,
    pub issued_at: u64,
    pub ttl_secs: u64,
}

#[derive(Debug, Default)]
pub struct RevocationList {
    revoked: HashSet<String>,
}

impl RevocationList {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn revoke(&mut self, id: &str) {
        self.revoked.insert(id.to_string());
    }

    pub fn is_revoked(&self, id: &str) -> bool {
        self.revoked.contains(id)
    }

    pub fn is_usable(&self, c: &Cred, now: u64) -> bool {
        !self.is_revoked(&c.id) && now < c.issued_at.saturating_add(c.ttl_secs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn revoke_ends_usability() {
        let c = Cred {
            id: "cred-1".into(),
            issued_at: 0,
            ttl_secs: 100,
        };
        let mut rl = RevocationList::new();
        assert!(rl.is_usable(&c, 10));
        rl.revoke("cred-1");
        assert!(!rl.is_usable(&c, 10));
    }
}
