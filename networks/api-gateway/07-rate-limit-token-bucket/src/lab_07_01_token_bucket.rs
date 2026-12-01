//! Lab 07-01 — Token bucket refill + take
//!
//! **WHY:** Smooth rate limiting without hard fixed windows only.
//! **WORKED EXAMPLE:** Refill by elapsed time, then try_take.
//! **HARD MODE:** Wipe; rebuild bucket math.

#[derive(Debug, Clone)]
pub struct TokenBucket {
    pub capacity: f64,
    pub tokens: f64,
    pub refill_per_sec: f64,
    pub last_ts: f64,
}

impl TokenBucket {
    pub fn new(capacity: f64, refill_per_sec: f64, now: f64) -> Self {
        Self {
            capacity,
            tokens: capacity,
            refill_per_sec,
            last_ts: now,
        }
    }

    pub fn refill(&mut self, now: f64) {
        let dt = (now - self.last_ts).max(0.0);
        self.tokens = (self.tokens + dt * self.refill_per_sec).min(self.capacity);
        self.last_ts = now;
    }

    pub fn try_take(&mut self, now: f64, n: f64) -> bool {
        self.refill(now);
        if self.tokens >= n {
            self.tokens -= n;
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
    fn takes_and_refills() {
        let mut b = TokenBucket::new(2.0, 1.0, 0.0);
        assert!(b.try_take(0.0, 1.0));
        assert!(b.try_take(0.0, 1.0));
        assert!(!b.try_take(0.0, 1.0));
        assert!(b.try_take(1.0, 1.0));
    }
}
