//! Lab 09-02 — Overflow metric
//!
//! **WHY:** Drops must be visible.
//! **WORKED EXAMPLE:** Increment overflow when rate exceeded.
//! **HARD MODE:** Wipe; rebuild RateLimiter.
//! **FIDELITY:** Per-key rate limit with explicit overflow counter.

#[derive(Debug, Default)]
pub struct RateLimiter {
    seen: std::collections::BTreeMap<String, u64>,
    pub limit: u64,
    pub overflow: u64,
}

impl RateLimiter {
    pub fn new(limit: u64) -> Self {
        Self {
            seen: Default::default(),
            limit,
            overflow: 0,
        }
    }

    pub fn allow(&mut self, key: &str) -> bool {
        let n = self.seen.entry(key.to_string()).or_insert(0);
        if *n < self.limit {
            *n += 1;
            true
        } else {
            self.overflow = self.overflow.saturating_add(1);
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_overflow() {
        let mut rl = RateLimiter::new(2);
        assert!(rl.allow("svc"));
        assert!(rl.allow("svc"));
        assert!(!rl.allow("svc"));
        assert!(!rl.allow("svc"));
        assert_eq!(rl.overflow, 2);
    }
}
