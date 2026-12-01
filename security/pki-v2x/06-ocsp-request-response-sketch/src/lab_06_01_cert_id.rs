//! Lab 06-01 — OCSP CertID
//!
//! **WHY:** OCSP asks about a specific issuer+serial binding.
//! **WORKED EXAMPLE:** Build CertId from issuer hash sketch + serial.
//! **HARD MODE:** Wipe; rebuild CertId alone.
//! DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CertId {
    pub issuer_name_hash: [u8; 4], // tiny invented hash sketch
    pub serial: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CertIdError {
    EmptyIssuer,
}

/// Toy 4-byte "hash": first 4 bytes of issuer utf8, zero-padded.
pub fn make_cert_id(issuer: &str, serial: u64) -> Result<CertId, CertIdError> {
    if issuer.is_empty() {
        return Err(CertIdError::EmptyIssuer);
    }
    let b = issuer.as_bytes();
    let mut h = [0u8; 4];
    for (i, byte) in b.iter().take(4).enumerate() {
        h[i] = *byte;
    }
    Ok(CertId {
        issuer_name_hash: h,
        serial,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_cert_id() {
        let id = make_cert_id("Root", 42).unwrap();
        assert_eq!(id.serial, 42);
        assert_eq!(&id.issuer_name_hash, b"Root");
    }

    #[test]
    fn empty_issuer_fails() {
        assert_eq!(make_cert_id("", 1), Err(CertIdError::EmptyIssuer));
    }
}
