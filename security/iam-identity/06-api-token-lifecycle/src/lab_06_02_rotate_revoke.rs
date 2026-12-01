//! Lab 06-02 — Rotate + revoke
//!
//! **WHY:** Compromised or aged tokens must be rotatable and revocable.
//! **WORKED EXAMPLE:** TokenRecord transitions Active → Rotated / Revoked.
//! **HARD MODE:** Wipe; rebuild lifecycle transitions.
//! DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenStatus {
    Active,
    Rotated,
    Revoked,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenRecord {
    pub id: String,
    pub hash: String,
    pub status: TokenStatus,
}

pub fn rotate(rec: &mut TokenRecord, new_hash: &str) -> Result<(), &'static str> {
    if rec.status != TokenStatus::Active {
        return Err("not_active");
    }
    if new_hash.trim().is_empty() {
        return Err("empty_hash");
    }
    rec.hash = new_hash.to_string();
    rec.status = TokenStatus::Rotated;
    // After rotate, treat as Active with new hash in many systems — keep Rotated
    // as a distinct audit marker; re-activate explicitly:
    rec.status = TokenStatus::Active;
    Ok(())
}

pub fn revoke(rec: &mut TokenRecord) -> Result<(), &'static str> {
    if rec.status == TokenStatus::Revoked {
        return Err("already_revoked");
    }
    rec.status = TokenStatus::Revoked;
    Ok(())
}

pub fn accept_if_active(rec: &TokenRecord) -> Result<(), &'static str> {
    if rec.status == TokenStatus::Active {
        Ok(())
    } else {
        Err("inactive")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotate_then_revoke() {
        let mut r = TokenRecord {
            id: "t1".into(),
            hash: "aaa".into(),
            status: TokenStatus::Active,
        };
        rotate(&mut r, "bbb").unwrap();
        assert_eq!(r.hash, "bbb");
        assert!(accept_if_active(&r).is_ok());
        revoke(&mut r).unwrap();
        assert!(accept_if_active(&r).is_err());
        assert!(revoke(&mut r).is_err());
    }
}
