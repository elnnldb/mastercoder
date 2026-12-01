//! Lab 07-01 — OTP replay lookaside store
//! Failure modes: replay · capacity · empty-key

use std::collections::{HashSet, VecDeque};

#[derive(Debug, Default)]
pub struct ReplayStore {
    order: VecDeque<String>,
    set: HashSet<String>,
    cap: usize,
}

impl ReplayStore {
    pub fn new(cap: usize) -> Result<Self, &'static str> {
        if cap == 0 { return Err("capacity"); }
        Ok(Self { order: VecDeque::new(), set: HashSet::new(), cap })
    }

    pub fn accept(&mut self, key: &str) -> Result<(), &'static str> {
        if key.is_empty() { return Err("empty-key"); }
        if self.set.contains(key) { return Err("replay"); }
        if self.order.len() >= self.cap {
            if let Some(old) = self.order.pop_front() {
                self.set.remove(&old);
            }
        }
        self.order.push_back(key.into());
        self.set.insert(key.into());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn blocks_replay() {
        let mut s = ReplayStore::new(2).unwrap();
        s.accept("t=1:code").unwrap();
        assert_eq!(s.accept("t=1:code"), Err("replay"));
        s.accept("t=2:code").unwrap();
        s.accept("t=3:code").unwrap(); // evicts first
        assert!(s.accept("t=1:code").is_ok());
    }
}
