//! Lab 01-01 — Fixed-slot capture ring
//!
//! **WHY:** Capture rings bound memory; slots hold accepted frames.
//! **WORKED EXAMPLE:** Push into fixed capacity ring; track length.
//! **HARD MODE:** Wipe; rebuild `CaptureRing`.
//! AUTHORIZED LAB ONLY — synthetic frames; FIDELITY sketch.

#[derive(Debug)]
pub struct CaptureRing {
    slots: Vec<Option<Vec<u8>>>,
    head: usize,
    len: usize,
}

impl CaptureRing {
    pub fn with_capacity(n: usize) -> Self {
        Self {
            slots: (0..n).map(|_| None).collect(),
            head: 0,
            len: 0,
        }
    }

    pub fn capacity(&self) -> usize {
        self.slots.len()
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_full(&self) -> bool {
        self.len == self.capacity()
    }

    /// Push when not full. Returns false if full (caller must count drop).
    pub fn try_push(&mut self, frame: Vec<u8>) -> bool {
        if self.is_full() {
            return false;
        }
        let idx = (self.head + self.len) % self.capacity();
        self.slots[idx] = Some(frame);
        self.len += 1;
        true
    }

    pub fn pop(&mut self) -> Option<Vec<u8>> {
        if self.len == 0 {
            return None;
        }
        let out = self.slots[self.head].take();
        self.head = (self.head + 1) % self.capacity();
        self.len -= 1;
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fills_slots() {
        let mut r = CaptureRing::with_capacity(2);
        assert!(r.try_push(vec![1]));
        assert!(r.try_push(vec![2]));
        assert!(r.is_full());
        assert!(!r.try_push(vec![3]));
        assert_eq!(r.pop(), Some(vec![1]));
        assert_eq!(r.len(), 1);
    }
}
