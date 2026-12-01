//! Lab 09-02 — Per-IP throttle
//!
//! **WHY:** Isolate noisy clients without global outage.
//! **WORKED EXAMPLE:** same IP denied after N; other IP still ok.
//! **HARD MODE:** Rebuild map of buckets.
//! DEFENSIVE ONLY.

use crate::lab_09_01_token_bucket::TokenBucket;
use std::collections::HashMap;

#[derive(Debug)]
pub struct IpThrottle {
    capacity: f64,
    refill_per_sec: f64,
    buckets: HashMap<String, TokenBucket>,
}

impl IpThrottle {
    pub fn new(capacity: f64, refill_per_sec: f64) -> Self {
        Self {
            capacity,
            refill_per_sec,
            buckets: HashMap::new(),
        }
    }

    pub fn allow(&mut self, ip: &str, now: f64) -> bool {
        let b = self
            .buckets
            .entry(ip.to_string())
            .or_insert_with(|| TokenBucket::new(self.capacity, self.refill_per_sec, now));
        b.allow(now, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn per_ip() {
        let mut t = IpThrottle::new(1.0, 0.0);
        assert!(t.allow("1.1.1.1", 0.0));
        assert!(!t.allow("1.1.1.1", 0.0));
        assert!(t.allow("2.2.2.2", 0.0));
    }
}
