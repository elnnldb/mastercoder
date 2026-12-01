//! Lab 09-01 — Token-bucket rate limit
//!
//! **WHY:** Rate limits blunt abuse and flooding (defense).
//! **WORKED EXAMPLE:** capacity 3, refill 1/s — fourth immediate call denied.
//! **HARD MODE:** Rebuild bucket without looking.
//! DEFENSIVE ONLY.

#[derive(Debug, Clone)]
pub struct TokenBucket {
    pub capacity: f64,
    pub refill_per_sec: f64,
    pub tokens: f64,
    pub last_ts: f64,
}

impl TokenBucket {
    pub fn new(capacity: f64, refill_per_sec: f64, now: f64) -> Self {
        Self {
            capacity,
            refill_per_sec,
            tokens: capacity,
            last_ts: now,
        }
    }

    pub fn allow(&mut self, now: f64, cost: f64) -> bool {
        let elapsed = (now - self.last_ts).max(0.0);
        self.tokens = (self.tokens + elapsed * self.refill_per_sec).min(self.capacity);
        self.last_ts = now;
        if self.tokens >= cost {
            self.tokens -= cost;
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
    fn burst_then_deny() {
        let mut b = TokenBucket::new(3.0, 1.0, 0.0);
        assert!(b.allow(0.0, 1.0));
        assert!(b.allow(0.0, 1.0));
        assert!(b.allow(0.0, 1.0));
        assert!(!b.allow(0.0, 1.0));
        assert!(b.allow(1.0, 1.0));
    }
}
