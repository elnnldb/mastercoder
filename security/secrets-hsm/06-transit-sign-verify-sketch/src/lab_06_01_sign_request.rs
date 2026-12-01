//! Lab 06-01 — Sign request struct
//!
//! **WHY:** Transit signing keeps private keys in the store; apps send digest + key_id.
//! **WORKED EXAMPLE:** SignRequest validation + sketch signature bytes.
//! **HARD MODE:** Wipe; rebuild SignRequest gate from fields alone.
//! DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignRequest {
    pub key_id: String,
    pub input: Vec<u8>,
    pub hash_algorithm: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignError {
    EmptyKeyId,
    EmptyInput,
    UnsupportedHash,
}

pub fn validate_sign(req: &SignRequest) -> Result<(), SignError> {
    if req.key_id.trim().is_empty() {
        return Err(SignError::EmptyKeyId);
    }
    if req.input.is_empty() {
        return Err(SignError::EmptyInput);
    }
    match req.hash_algorithm.as_str() {
        "sha2-256" | "sha2-512" => Ok(()),
        _ => Err(SignError::UnsupportedHash),
    }
}

/// Teaching sketch — NOT a real signature; binds key_id + input length.
pub fn sketch_sign(req: &SignRequest) -> Result<Vec<u8>, SignError> {
    validate_sign(req)?;
    let mut out = Vec::new();
    out.extend_from_slice(req.key_id.as_bytes());
    out.push(b'|');
    out.extend_from_slice(&(req.input.len() as u32).to_be_bytes());
    out.extend_from_slice(&req.input);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signs_ok() {
        let req = SignRequest {
            key_id: "transit/signing".into(),
            input: b"digest".to_vec(),
            hash_algorithm: "sha2-256".into(),
        };
        assert!(sketch_sign(&req).unwrap().starts_with(b"transit/signing|"));
    }

    #[test]
    fn bad_hash() {
        let req = SignRequest {
            key_id: "k".into(),
            input: b"x".to_vec(),
            hash_algorithm: "md5".into(),
        };
        assert_eq!(validate_sign(&req), Err(SignError::UnsupportedHash));
    }
}
