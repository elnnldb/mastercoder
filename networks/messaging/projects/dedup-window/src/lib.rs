//! message-id idempotency window with TTL expiry.

use std::collections::{HashMap, VecDeque};

#[derive(Debug)]
pub struct Dedup {
    pub order: VecDeque<(String, u64)>,
    pub set: HashMap<String, u64>,
    pub ttl: u64,
    pub cap: usize,
}

impl Dedup {
    pub fn new(ttl: u64, cap: usize) -> Result<Self, &'static str> {
        if ttl == 0 || cap == 0 { return Err("bad-config"); }
        Ok(Self { order: VecDeque::new(), set: HashMap::new(), ttl, cap })
    }
    fn expire(&mut self, now: u64) {
        while let Some((id, t)) = self.order.front() {
            if now.saturating_sub(*t) >= self.ttl {
                let id = id.clone();
                self.order.pop_front();
                self.set.remove(&id);
            } else { break; }
        }
    }
    pub fn accept(&mut self, id: &str, now: u64) -> Result<(), &'static str> {
        if id.is_empty() { return Err("empty-id"); }
        self.expire(now);
        if self.set.contains_key(id) { return Err("duplicate"); }
        if self.order.len() >= self.cap {
            if let Some((old, _)) = self.order.pop_front() { self.set.remove(&old); }
        }
        self.order.push_back((id.into(), now));
        self.set.insert(id.into(), now);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dedup_and_expire() {
        let mut d = Dedup::new(10, 8).unwrap();
        assert!(d.accept("m1", 0).is_ok());
        assert_eq!(d.accept("m1", 1), Err("duplicate"));
        assert!(d.accept("m1", 20).is_ok());
    }
}
