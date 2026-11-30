//! Lab 03-03 — Fixed-capacity ring buffer queue
//!
//! **Why this matters:** Bounded queues underpin streaming pipelines and embedded systems.
//! Ring indices modulo capacity reuse storage without shifting elements.
//!
//! **Worked example:** cap=2: push 1,2 (full), push 3 fails, pop→1 frees slot at head, push 3 wraps.
//!
//! **Complexity:** push/pop `O(1)`; space `O(cap)`.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

pub struct RingBuffer<T> {
    data: Vec<Option<T>>,
    head: usize,
    tail: usize,
    len: usize,
    cap: usize,
    _marker: std::marker::PhantomData<T>,
}

impl<T> RingBuffer<T> {
    pub fn with_capacity(cap: usize) -> Self {
        Self {
            data: (0..cap).map(|_| None).collect(),
            head: 0,
            tail: 0,
            len: 0,
            cap,
            _marker: std::marker::PhantomData,
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// false if full
    pub fn push_back(&mut self, val: T) -> bool {
        if self.cap == 0 || self.len == self.cap {
            return false;
        }
        self.data[self.tail] = Some(val);
        self.tail = (self.tail + 1) % self.cap;
        self.len += 1;
        true
    }

    pub fn pop_front(&mut self) -> Option<T> {
        if self.is_empty() {
            return None;
        }
        let val = self.data[self.head].take();
        self.head = (self.head + 1) % self.cap;
        self.len -= 1;
        val
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ring() {
        let mut q = RingBuffer::with_capacity(2);
        assert!(q.push_back(1));
        assert!(q.push_back(2));
        assert!(!q.push_back(3));
        assert_eq!(q.pop_front(), Some(1));
        assert!(q.push_back(3));
        assert_eq!(q.pop_front(), Some(2));
        assert_eq!(q.pop_front(), Some(3));
        assert_eq!(q.pop_front(), None);
    }
}