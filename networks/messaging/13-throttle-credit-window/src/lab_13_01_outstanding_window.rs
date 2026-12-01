//! Lab 13-01 — SMPP outstanding PDU window
//!
//! **WHY:** SMPP sessions limit unacked PDUs (windowing) for flow control.
//! **WORKED EXAMPLE:** Acquire/release credits by sequence number.
//! **HARD MODE:** Wipe; rebuild window.

use std::collections::HashSet;

#[derive(Debug)]
pub struct PduWindow {
    pub max_outstanding: usize,
    outstanding: HashSet<u32>,
}

impl PduWindow {
    pub fn new(max_outstanding: usize) -> Self {
        Self {
            max_outstanding,
            outstanding: HashSet::new(),
        }
    }

    pub fn try_send(&mut self, seq: u32) -> bool {
        if self.outstanding.len() >= self.max_outstanding {
            return false;
        }
        self.outstanding.insert(seq)
    }

    pub fn on_resp(&mut self, seq: u32) -> bool {
        self.outstanding.remove(&seq)
    }

    pub fn outstanding(&self) -> usize {
        self.outstanding.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_when_full() {
        let mut w = PduWindow::new(2);
        assert!(w.try_send(1));
        assert!(w.try_send(2));
        assert!(!w.try_send(3));
        assert!(w.on_resp(1));
        assert!(w.try_send(3));
        assert_eq!(w.outstanding(), 2);
    }
}
