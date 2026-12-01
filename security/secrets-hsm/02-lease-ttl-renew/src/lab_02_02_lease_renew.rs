//! Lab 02-02 — Lease renew gate
//!
//! **WHY:** Renew extends TTL only while lease is still valid and under max_ttl.
//! **WORKED EXAMPLE:** renew fails if expired or would exceed max.
//! **HARD MODE:** Wipe; rebuild renew from Lease + max_ttl alone.
//! DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lease {
    pub id: String,
    pub issued_at: u64,
    pub ttl_secs: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RenewError {
    Expired,
    ExceedsMaxTtl,
    ZeroIncrement,
}

impl Lease {
    pub fn expires_at(&self) -> u64 {
        self.issued_at.saturating_add(self.ttl_secs)
    }

    pub fn is_valid(&self, now: u64) -> bool {
        now < self.expires_at()
    }

    /// Extend ttl by `increment`, but total lifetime from issued_at must stay ≤ max_ttl.
    pub fn renew(&mut self, now: u64, increment: u64, max_ttl: u64) -> Result<(), RenewError> {
        if !self.is_valid(now) {
            return Err(RenewError::Expired);
        }
        if increment == 0 {
            return Err(RenewError::ZeroIncrement);
        }
        let new_ttl = self.ttl_secs.saturating_add(increment);
        if new_ttl > max_ttl {
            return Err(RenewError::ExceedsMaxTtl);
        }
        self.ttl_secs = new_ttl;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lease() -> Lease {
        Lease {
            id: "lease-1".into(),
            issued_at: 1_000,
            ttl_secs: 60,
        }
    }

    #[test]
    fn renew_extends() {
        let mut l = lease();
        l.renew(1_010, 30, 300).unwrap();
        assert_eq!(l.ttl_secs, 90);
    }

    #[test]
    fn renew_rejects_expired() {
        let mut l = lease();
        assert_eq!(l.renew(1_100, 10, 300), Err(RenewError::Expired));
    }

    #[test]
    fn renew_rejects_over_max() {
        let mut l = lease();
        assert_eq!(l.renew(1_010, 300, 200), Err(RenewError::ExceedsMaxTtl));
    }
}
