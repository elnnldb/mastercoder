//! Lab 04-01 — Bounded queue with drop-oldest
//!
//! **WHY:** Unbounded buffers turn latency spikes into OOM. Bound + policy.
//! **WORKED EXAMPLE:** capacity 2; push 3 → drop oldest; len==2.
//! **HARD MODE:** Wipe; implement drop-newest; when is each policy right?

use std::collections::VecDeque;

pub struct BoundedDropOldest<T> {
    q: VecDeque<T>,
    pub capacity: usize,
    pub dropped: usize,
}

impl<T> BoundedDropOldest<T> {
    pub fn new(capacity: usize) -> Self {
        assert!(capacity >= 1, "capacity");
        Self { q: VecDeque::new(), capacity, dropped: 0 }
    }
    pub fn push(&mut self, item: T) {
        if self.q.len() >= self.capacity {
            self.q.pop_front();
            self.dropped += 1;
        }
        self.q.push_back(item);
    }
    pub fn pop(&mut self) -> Option<T> { self.q.pop_front() }
    pub fn len(&self) -> usize { self.q.len() }
    pub fn is_empty(&self) -> bool { self.q.is_empty() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn drop_oldest() {
        let mut q = BoundedDropOldest::new(2);
        q.push(1);
        q.push(2);
        q.push(3);
        assert_eq!(q.len(), 2);
        assert_eq!(q.dropped, 1);
        assert_eq!(q.pop(), Some(2));
        assert_eq!(q.pop(), Some(3));
    }
}
