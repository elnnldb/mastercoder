//! Lab 16-02 — Stale reader on old key during window; after revoke fails
//!
//! **WHY:** Brownout = readers lag on old key; revoke must cut them off.
//! **WORKED EXAMPLE:** Reader with k-old succeeds in window; after revoke → Err.
//! **HARD MODE:** Wipe; rebuild `RotationState::reader_decrypt` and `revoke_old`.
//! DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.

use crate::lab_16_01_dual_write_active_keys::DualWriteStore;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecryptError {
    KeyRevoked,
    MissingCiphertext,
    BadFormat,
}

#[derive(Debug, Clone)]
pub struct Reader {
    pub key_id: String,
}

#[derive(Debug, Clone)]
pub struct RotationState {
    pub store: DualWriteStore,
    pub old_revoked: bool,
}

impl RotationState {
    pub fn start(old: &str, new: &str) -> Self {
        Self {
            store: DualWriteStore::new(old, new),
            old_revoked: false,
        }
    }

    pub fn active_key_ids(&self) -> Vec<&str> {
        if self.old_revoked {
            vec![self.store.new_key_id.as_str()]
        } else {
            self.store.active_key_ids()
        }
    }

    pub fn revoke_old(&mut self) {
        self.old_revoked = true;
    }

    pub fn reader_decrypt(&self, reader: &Reader, path: &str) -> Result<String, DecryptError> {
        if !self.active_key_ids().iter().any(|k| *k == reader.key_id) {
            return Err(DecryptError::KeyRevoked);
        }
        let ct = self
            .store
            .ciphertext_for(path, &reader.key_id)
            .ok_or(DecryptError::MissingCiphertext)?;
        let prefix = format!("{}|", reader.key_id);
        ct.strip_prefix(&prefix)
            .map(str::to_string)
            .ok_or(DecryptError::BadFormat)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stale_reader_ok_during_window_then_fails() {
        let mut rot = RotationState::start("k-old", "k-new");
        rot.store.dual_write("secret/db", "pw");

        let stale = Reader {
            key_id: "k-old".into(),
        };
        let fresh = Reader {
            key_id: "k-new".into(),
        };

        assert_eq!(rot.reader_decrypt(&stale, "secret/db").unwrap(), "pw");
        assert_eq!(rot.reader_decrypt(&fresh, "secret/db").unwrap(), "pw");

        rot.revoke_old();
        assert_eq!(
            rot.reader_decrypt(&stale, "secret/db").unwrap_err(),
            DecryptError::KeyRevoked
        );
        assert_eq!(rot.reader_decrypt(&fresh, "secret/db").unwrap(), "pw");
    }
}
