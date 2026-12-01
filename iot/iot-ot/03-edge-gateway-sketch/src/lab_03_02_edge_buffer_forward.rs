//! Lab 03-02 — Edge buffer & forward
//!
//! **WHY:** Edges buffer when cloud is down — bound the buffer or lose history forever.
//! **WORKED EXAMPLE:** offline stores; online flushes in order.
//! **HARD MODE:** Wipe; add drop-oldest; teach store-and-forward.

use std::collections::VecDeque;

pub struct EdgeBuffer {
    pub capacity: usize,
    buf: VecDeque<i32>,
    pub online: bool,
    pub forwarded: Vec<i32>,
}

impl EdgeBuffer {
    pub fn new(capacity: usize) -> Self {
        Self { capacity, buf: VecDeque::new(), online: true, forwarded: Vec::new() }
    }
    pub fn ingest(&mut self, event: i32) {
        if self.online {
            self.forwarded.push(event);
            return;
        }
        if self.buf.len() >= self.capacity {
            self.buf.pop_front();
        }
        self.buf.push_back(event);
    }
    pub fn go_online(&mut self) {
        self.online = true;
        while let Some(e) = self.buf.pop_front() {
            self.forwarded.push(e);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn buffer() {
        let mut e = EdgeBuffer::new(2);
        e.online = false;
        e.ingest(1);
        e.ingest(2);
        e.ingest(3);
        e.go_online();
        assert_eq!(e.forwarded, vec![2, 3]);
    }
}

