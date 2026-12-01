//! Lab 07-02 — Per-key bucket map
//!
//! **WHY:** Rate limits are usually per client/API key, not global only.
//! **WORKED EXAMPLE:** HashMap of buckets keyed by client id.
//! **HARD MODE:** Wipe; rebuild per-key limiter.

use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct TokenBucket {
    pub capacity: f64,
    pub tokens: f64,
    pub refill_per_sec: f64,
    pub last_ts: f64,
}

impl TokenBucket {
    fn new(capacity: f64, refill_per_sec: f64, now: f64) -> Self {
        Self {
            capacity,
            tokens: capacity,
            refill_per_sec,
            last_ts: now,
        }
    }

    fn try_take(&mut self, now: f64, n: f64) -> bool {
        let dt = (now - self.last_ts).max(0.0);
        self.tokens = (self.tokens + dt * self.refill_per_sec).min(self.capacity);
        self.last_ts = now;
        if self.tokens >= n {
            self.tokens -= n;
            true
        } else {
            false
        }
    }
}

#[derive(Debug, Default)]
pub struct PerKeyLimiter {
    buckets: HashMap<String, TokenBucket>,
    capacity: f64,
    refill_per_sec: f64,
}

impl PerKeyLimiter {
    pub fn new(capacity: f64, refill_per_sec: f64) -> Self {
        Self {
            buckets: HashMap::new(),
            capacity,
            refill_per_sec,
        }
    }

    pub fn allow(&mut self, key: &str, now: f64) -> bool {
        let b = self
            .buckets
            .entry(key.to_string())
            .or_insert_with(|| TokenBucket::new(self.capacity, self.refill_per_sec, now));
        b.try_take(now, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_independent() {
        let mut lim = PerKeyLimiter::new(1.0, 0.0);
        assert!(lim.allow("a", 0.0));
        assert!(!lim.allow("a", 0.0));
        assert!(lim.allow("b", 0.0));
    }
}
