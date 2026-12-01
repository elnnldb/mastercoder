//! Per-client token bucket limiter — host-only (no Redis).

use std::collections::HashMap;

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

    pub fn remaining(&self) -> f64 {
        self.tokens
    }
}

#[derive(Debug, Default, Clone)]
pub struct LimiterStats {
    pub allows: u64,
    pub denies: u64,
}

impl LimiterStats {
    pub fn total(&self) -> u64 {
        self.allows + self.denies
    }
}

/// Multi-key limiter: each client key owns an independent bucket.
#[derive(Debug)]
pub struct TokenBucketLimiter {
    capacity: f64,
    refill_per_sec: f64,
    buckets: HashMap<String, TokenBucket>,
    stats: HashMap<String, LimiterStats>,
}

impl TokenBucketLimiter {
    pub fn new(capacity: f64, refill_per_sec: f64) -> Self {
        Self {
            capacity,
            refill_per_sec,
            buckets: HashMap::new(),
            stats: HashMap::new(),
        }
    }

    fn bucket_mut(&mut self, key: &str, now: f64) -> &mut TokenBucket {
        let cap = self.capacity;
        let refill = self.refill_per_sec;
        self.buckets
            .entry(key.to_string())
            .or_insert_with(|| TokenBucket::new(cap, refill, now))
    }

    pub fn allow(&mut self, key: &str, now: f64, cost: f64) -> bool {
        let ok = self.bucket_mut(key, now).try_take(now, cost);
        let s = self.stats.entry(key.to_string()).or_default();
        if ok {
            s.allows += 1;
        } else {
            s.denies += 1;
        }
        ok
    }

    pub fn remaining(&mut self, key: &str, now: f64) -> f64 {
        let b = self.bucket_mut(key, now);
        b.refill(now);
        b.remaining()
    }

    pub fn stats_for(&self, key: &str) -> LimiterStats {
        self.stats.get(key).cloned().unwrap_or_default()
    }

    pub fn deny_count(&self, key: &str) -> u64 {
        self.stats_for(key).denies
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capacity_and_refill_math() {
        let mut b = TokenBucket::new(2.0, 1.0, 0.0);
        assert!(b.try_take(0.0, 1.0));
        assert!(b.try_take(0.0, 1.0));
        assert!(!b.try_take(0.0, 1.0));
        assert!((b.remaining() - 0.0).abs() < 1e-9);
        assert!(b.try_take(1.0, 1.0));
        assert!((b.remaining()).abs() < 1e-9);
    }

    #[test]
    fn per_client_key_isolation() {
        let mut lim = TokenBucketLimiter::new(1.0, 0.0);
        assert!(lim.allow("alice", 0.0, 1.0));
        assert!(!lim.allow("alice", 0.0, 1.0));
        // Bob still has a full bucket.
        assert!(lim.allow("bob", 0.0, 1.0));
        assert_eq!(lim.deny_count("alice"), 1);
        assert_eq!(lim.deny_count("bob"), 0);
    }

    #[test]
    fn deny_counter_and_remaining_introspection() {
        let mut lim = TokenBucketLimiter::new(3.0, 1.0);
        assert!(lim.allow("k", 0.0, 2.0));
        assert!((lim.remaining("k", 0.0) - 1.0).abs() < 1e-9);
        assert!(!lim.allow("k", 0.0, 2.0));
        let s = lim.stats_for("k");
        assert_eq!(s.allows, 1);
        assert_eq!(s.denies, 1);
        // After 2s refill at 1/s, remaining climbs toward capacity.
        let rem = lim.remaining("k", 2.0);
        assert!((rem - 3.0).abs() < 1e-9 || rem >= 2.9);
    }

    #[test]
    fn refill_caps_at_capacity() {
        let mut b = TokenBucket::new(5.0, 100.0, 0.0);
        b.try_take(0.0, 1.0);
        b.refill(10.0);
        assert!((b.tokens - 5.0).abs() < 1e-9);
    }
}
