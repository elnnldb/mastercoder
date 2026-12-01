//! Lab 04-01 — Ring time-series buffer
//!
//! **WHY:** Fixed rings keep recent samples without unbounded growth.
//! **WORKED EXAMPLE:** capacity 3; 4th overwrites oldest.
//! **HARD MODE:** Wipe; add time index; teach aliasing.

use std::collections::VecDeque;

pub struct RingTs {
    q: VecDeque<(i64, f64)>,
    capacity: usize,
}

impl RingTs {
    pub fn new(capacity: usize) -> Self {
        Self { q: VecDeque::with_capacity(capacity), capacity }
    }
    pub fn add(&mut self, ts: i64, value: f64) {
        if self.q.len() == self.capacity {
            self.q.pop_front();
        }
        self.q.push_back((ts, value));
    }
    pub fn values(&self) -> Vec<f64> {
        self.q.iter().map(|(_, v)| *v).collect()
    }
    pub fn len(&self) -> usize { self.q.len() }
    pub fn is_empty(&self) -> bool { self.q.is_empty() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ring() {
        let mut r = RingTs::new(3);
        for i in 0..4 {
            r.add(i, i as f64);
        }
        assert_eq!(r.values(), vec![1.0, 2.0, 3.0]);
    }
}

