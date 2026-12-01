//! Lab 06-01 — Issue + hash-at-rest
//!
//! **WHY:** Plaintext API secrets in the DB are a breach amplifier.
//! **WORKED EXAMPLE:** Issue returns plaintext once; store only a hash handle.
//! **HARD MODE:** Wipe; rebuild issue_token + verify_presented.
//! DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IssuedToken {
    /// Shown once to the caller — never persist.
    pub plaintext: String,
    /// Persist this only.
    pub hash: String,
}

/// Toy hash for sketches (not a production KDF).
pub fn hash_secret(plaintext: &str) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in plaintext.as_bytes() {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{:016x}", h)
}

pub fn issue_token(id: &str, secret_material: &str) -> Result<IssuedToken, &'static str> {
    if id.trim().is_empty() || secret_material.trim().is_empty() {
        return Err("empty");
    }
    let plaintext = format!("{id}.{secret_material}");
    Ok(IssuedToken {
        hash: hash_secret(&plaintext),
        plaintext,
    })
}

pub fn verify_presented(stored_hash: &str, presented: &str) -> bool {
    hash_secret(presented) == stored_hash
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn issues_and_verifies() {
        let t = issue_token("tok-1", "s3cret").unwrap();
        assert!(verify_presented(&t.hash, &t.plaintext));
        assert!(!verify_presented(&t.hash, "wrong"));
    }

    #[test]
    fn rejects_empty() {
        assert!(issue_token(" ", "x").is_err());
    }
}
