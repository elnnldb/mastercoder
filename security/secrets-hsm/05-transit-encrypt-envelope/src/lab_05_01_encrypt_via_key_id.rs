//! Lab 05-01 — Encrypt request via transit key id
//!
//! **WHY:** Transit keeps keys in the store; apps send plaintext + key_id only.
//! **WORKED EXAMPLE:** EncryptRequest validates key_id + non-empty plaintext.
//! **HARD MODE:** Wipe; rebuild request gate from fields alone.
//! DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncryptRequest {
    pub key_id: String,
    pub plaintext: Vec<u8>,
    pub context: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EncryptError {
    EmptyKeyId,
    EmptyPlaintext,
}

pub fn validate_encrypt(req: &EncryptRequest) -> Result<(), EncryptError> {
    if req.key_id.trim().is_empty() {
        return Err(EncryptError::EmptyKeyId);
    }
    if req.plaintext.is_empty() {
        return Err(EncryptError::EmptyPlaintext);
    }
    Ok(())
}

/// Teaching-only "encrypt": prefix key_id + length (NOT crypto — envelope sketch).
pub fn sketch_encrypt(req: &EncryptRequest) -> Result<Vec<u8>, EncryptError> {
    validate_encrypt(req)?;
    let mut out = Vec::new();
    out.extend_from_slice(b"v1:");
    out.extend_from_slice(req.key_id.as_bytes());
    out.push(b':');
    out.extend_from_slice(&(req.plaintext.len() as u32).to_be_bytes());
    out.extend_from_slice(&req.plaintext);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encrypt_ok() {
        let req = EncryptRequest {
            key_id: "transit/app".into(),
            plaintext: b"hello".to_vec(),
            context: None,
        };
        let ct = sketch_encrypt(&req).unwrap();
        assert!(ct.starts_with(b"v1:transit/app:"));
    }

    #[test]
    fn rejects_empty_key() {
        let req = EncryptRequest {
            key_id: "".into(),
            plaintext: b"x".to_vec(),
            context: None,
        };
        assert_eq!(validate_encrypt(&req), Err(EncryptError::EmptyKeyId));
    }
}
