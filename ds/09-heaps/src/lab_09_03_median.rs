//! Lab 09-03 — Running median
//!
//! **Why this matters:** Two-heap median maintenance is the streaming stats pattern —
//! max-heap for lower half, min-heap for upper half, rebalance on insert.
//!
//! **Worked example:** 1,2 → lower {1}, upper {2} → median 1.5; add 3 → median 2.
//!
//! **Complexity:** `O(log n)` per insert; `O(1)` query.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

#[derive(Default)]
pub struct MedianFinder {
    low: BinaryHeap<i32>,
    high: BinaryHeap<Reverse<i32>>,
}

impl MedianFinder {
    pub fn new() -> Self {
        Self {
            low: BinaryHeap::new(),
            high: BinaryHeap::new(),
        }
    }

    pub fn add_num(&mut self, num: i32) {
        if self.low.is_empty() || num <= *self.low.peek().unwrap() {
            self.low.push(num);
        } else {
            self.high.push(Reverse(num));
        }
        if self.low.len() > self.high.len() + 1 {
            if let Some(x) = self.low.pop() {
                self.high.push(Reverse(x));
            }
        } else if self.high.len() > self.low.len() {
            if let Some(Reverse(x)) = self.high.pop() {
                self.low.push(x);
            }
        }
    }

    pub fn find_median(&self) -> f64 {
        if self.low.len() > self.high.len() {
            *self.low.peek().unwrap() as f64
        } else {
            let a = *self.low.peek().unwrap() as f64;
            let b = self.high.peek().unwrap().0 as f64;
            (a + b) / 2.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn median() {
        let mut m = MedianFinder::new();
        m.add_num(1);
        m.add_num(2);
        assert!((m.find_median() - 1.5).abs() < 1e-9);
        m.add_num(3);
        assert!((m.find_median() - 2.0).abs() < 1e-9);
    }
}