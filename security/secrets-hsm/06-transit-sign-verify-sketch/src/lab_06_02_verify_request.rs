//! Lab 06-02 — Verify request / result
//!
//! **WHY:** Verify returns a boolean result struct — never the private key.
//! **WORKED EXAMPLE:** VerifyRequest + VerifyResult; sketch matches sign format.
//! **HARD MODE:** Wipe; rebuild verify from SignRequest format alone.
//! DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifyRequest {
    pub key_id: String,
    pub input: Vec<u8>,
    pub signature: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifyResult {
    pub valid: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VerifyError {
    EmptyKeyId,
    EmptyInput,
    EmptySignature,
}

pub fn sketch_verify(req: &VerifyRequest) -> Result<VerifyResult, VerifyError> {
    if req.key_id.trim().is_empty() {
        return Err(VerifyError::EmptyKeyId);
    }
    if req.input.is_empty() {
        return Err(VerifyError::EmptyInput);
    }
    if req.signature.is_empty() {
        return Err(VerifyError::EmptySignature);
    }
    let mut expected = Vec::new();
    expected.extend_from_slice(req.key_id.as_bytes());
    expected.push(b'|');
    expected.extend_from_slice(&(req.input.len() as u32).to_be_bytes());
    expected.extend_from_slice(&req.input);
    Ok(VerifyResult {
        valid: expected == req.signature,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verifies_matching() {
        let input = b"msg".to_vec();
        let mut sig = Vec::new();
        sig.extend_from_slice(b"k|");
        sig.extend_from_slice(&(input.len() as u32).to_be_bytes());
        sig.extend_from_slice(&input);
        let r = sketch_verify(&VerifyRequest {
            key_id: "k".into(),
            input,
            signature: sig,
        })
        .unwrap();
        assert!(r.valid);
    }

    #[test]
    fn rejects_tamper() {
        let r = sketch_verify(&VerifyRequest {
            key_id: "k".into(),
            input: b"msg".to_vec(),
            signature: b"nope".to_vec(),
        })
        .unwrap();
        assert!(!r.valid);
    }
}
