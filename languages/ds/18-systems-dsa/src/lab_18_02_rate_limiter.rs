//! Lab 18-02 — Token bucket rate limiter
//!
//! **Why this matters:** Token buckets shape traffic for APIs and workers — refill proportional
//! to elapsed time, capped at burst capacity.
//!
//! **Worked example:** cap=2, rate=1/s: two instant allows, third fails; after 1s one token refills.
//!
//! **Complexity:** `O(1)` per `allow` call.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

pub struct TokenBucket {
    capacity: f64,
    refill_per_sec: f64,
    tokens: f64,
    last_ts: f64,
}

impl TokenBucket {
    pub fn new(capacity: f64, refill_per_sec: f64) -> Self {
        Self {
            capacity,
            refill_per_sec,
            tokens: capacity,
            last_ts: 0.0,
        }
    }

    fn refill(&mut self, t: f64) {
        if t > self.last_ts {
            let delta = t - self.last_ts;
            self.tokens = (self.tokens + delta * self.refill_per_sec).min(self.capacity);
            self.last_ts = t;
        }
    }

    /// Attempt to take 1 token at time `t` (seconds, non-decreasing calls).
    pub fn allow(&mut self, t: f64) -> bool {
        self.refill(t);
        if self.tokens >= 1.0 {
            self.tokens -= 1.0;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bucket() {
        let mut b = TokenBucket::new(2.0, 1.0);
        assert!(b.allow(0.0));
        assert!(b.allow(0.0));
        assert!(!b.allow(0.0));
        assert!(b.allow(1.0)); // refilled 1
        assert!(!b.allow(1.0));
        assert!(b.allow(3.0)); // +2 tokens but cap 2, take 1
    }
}