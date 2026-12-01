//! Lab 02-01 — Lease expire gate
//!
//! **WHY:** Short-lived leases limit blast radius of stolen credentials.
//! **WORKED EXAMPLE:** is_valid(now) fails after ttl.
//! **HARD MODE:** Wipe; rebuild Lease::is_valid from fields alone.
//! DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lease {
    pub id: String,
    pub issued_at: u64, // synthetic unix seconds
    pub ttl_secs: u64,
}

impl Lease {
    pub fn expires_at(&self) -> u64 {
        self.issued_at.saturating_add(self.ttl_secs)
    }

    pub fn is_valid(&self, now: u64) -> bool {
        now < self.expires_at()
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
    fn valid_before_expiry() {
        assert!(lease().is_valid(1_059));
    }

    #[test]
    fn expired_at_boundary() {
        assert!(!lease().is_valid(1_060));
    }
}
