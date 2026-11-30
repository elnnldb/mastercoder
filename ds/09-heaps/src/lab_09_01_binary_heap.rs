//! Lab 09-01 — Binary min-heap from scratch (i32)
//!
//! **Why this matters:** Heaps underpin priority queues, Dijkstra, and streaming medians.
//! Array indexing (parent at i/2, children at 2i, 2i+1) makes the structure cache-friendly.
//!
//! **Worked example:** Push 5,3,8,1,4 → sift-up keeps min at index 0 → pop yields sorted order 1,3,4,5,8.
//!
//! **Complexity:** push/pop `O(log n)`; peek `O(1)`.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

#[derive(Default)]
pub struct MinHeap {
    data: Vec<i32>,
}

impl MinHeap {
    pub fn new() -> Self {
        Self { data: Vec::new() }
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn push(&mut self, val: i32) {
        self.data.push(val);
        let mut i = self.data.len() - 1;
        while i > 0 {
            let parent = (i - 1) / 2;
            if self.data[i] >= self.data[parent] {
                break;
            }
            self.data.swap(i, parent);
            i = parent;
        }
    }

    pub fn peek(&self) -> Option<i32> {
        self.data.first().copied()
    }

    pub fn pop(&mut self) -> Option<i32> {
        if self.data.is_empty() {
            return None;
        }
        let last = self.data.len() - 1;
        self.data.swap(0, last);
        let min = self.data.pop();
        let mut i = 0usize;
        let n = self.data.len();
        loop {
            let l = 2 * i + 1;
            if l >= n {
                break;
            }
            let r = l + 1;
            let mut smallest = i;
            if self.data[l] < self.data[smallest] {
                smallest = l;
            }
            if r < n && self.data[r] < self.data[smallest] {
                smallest = r;
            }
            if smallest == i {
                break;
            }
            self.data.swap(i, smallest);
            i = smallest;
        }
        min
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heap_order() {
        let mut h = MinHeap::new();
        for x in [5, 3, 8, 1, 4] {
            h.push(x);
        }
        assert_eq!(h.peek(), Some(1));
        let mut out = vec![];
        while let Some(x) = h.pop() {
            out.push(x);
        }
        assert_eq!(out, vec![1, 3, 4, 5, 8]);
    }
}