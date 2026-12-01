//! Lab 13-02 — Seal current / verify both
//!
//! **WHY:** New data uses current key only; verification accepts either active key.
//! **WORKED EXAMPLE:** seal_key_id vs verify_key_ids.
//! **HARD MODE:** Wipe; rebuild from Keyring policy alone.
//! DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Keyring {
    pub current_id: String,
    pub previous_id: Option<String>,
}

impl Keyring {
    pub fn seal_key_id(&self) -> &str {
        &self.current_id
    }

    pub fn verify_key_ids(&self) -> Vec<&str> {
        let mut ids = vec![self.current_id.as_str()];
        if let Some(p) = &self.previous_id {
            ids.push(p.as_str());
        }
        ids
    }

    pub fn accepts_for_verify(&self, key_id: &str) -> bool {
        self.verify_key_ids().contains(&key_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seal_only_current() {
        let k = Keyring {
            current_id: "v2".into(),
            previous_id: Some("v1".into()),
        };
        assert_eq!(k.seal_key_id(), "v2");
        assert!(k.accepts_for_verify("v1"));
        assert!(k.accepts_for_verify("v2"));
        assert!(!k.accepts_for_verify("v0"));
    }
}
