//! Lab 05-02 — Envelope ciphertext struct
//!
//! **WHY:** Envelopes carry key_id + ciphertext so unwrap needs the right transit key.
//! **WORKED EXAMPLE:** CipherEnvelope parse/format without exposing raw keys.
//! **HARD MODE:** Wipe; rebuild envelope from key_id + ciphertext alone.
//! DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CipherEnvelope {
    pub key_id: String,
    pub ciphertext: Vec<u8>,
    pub version: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EnvError {
    EmptyKeyId,
    EmptyCiphertext,
}

impl CipherEnvelope {
    pub fn new(key_id: &str, ciphertext: Vec<u8>, version: u32) -> Result<Self, EnvError> {
        if key_id.trim().is_empty() {
            return Err(EnvError::EmptyKeyId);
        }
        if ciphertext.is_empty() {
            return Err(EnvError::EmptyCiphertext);
        }
        Ok(Self {
            key_id: key_id.into(),
            ciphertext,
            version,
        })
    }

    pub fn header(&self) -> String {
        format!("vault:v{version}:{key}", version = self.version, key = self.key_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn envelope_header() {
        let e = CipherEnvelope::new("transit/app", b"ct".to_vec(), 2).unwrap();
        assert_eq!(e.header(), "vault:v2:transit/app");
    }

    #[test]
    fn rejects_empty_ct() {
        assert_eq!(
            CipherEnvelope::new("k", vec![], 1),
            Err(EnvError::EmptyCiphertext)
        );
    }
}
