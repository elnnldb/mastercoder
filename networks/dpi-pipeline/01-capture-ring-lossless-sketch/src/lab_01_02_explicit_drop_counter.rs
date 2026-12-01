//! Lab 01-02 — Ring-full → explicit drop counter
//!
//! **WHY:** Accepted-path loss must never be silent.
//! **WORKED EXAMPLE:** When ring full, increment `drops_ring_full`.
//! **HARD MODE:** Wipe; rebuild `accept_or_count_drop`.
//! AUTHORIZED LAB ONLY — never silent loss of accepted frames.

use crate::lab_01_01_slot_ring_buffer::CaptureRing;

#[derive(Debug, Default)]
pub struct CaptureMetrics {
    pub accepted: u64,
    pub drops_ring_full: u64,
}

pub fn accept_or_count_drop(ring: &mut CaptureRing, metrics: &mut CaptureMetrics, frame: Vec<u8>) {
    if ring.try_push(frame) {
        metrics.accepted += 1;
    } else {
        metrics.drops_ring_full += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_drops_explicitly() {
        let mut ring = CaptureRing::with_capacity(1);
        let mut m = CaptureMetrics::default();
        accept_or_count_drop(&mut ring, &mut m, vec![9]);
        accept_or_count_drop(&mut ring, &mut m, vec![8]);
        assert_eq!(m.accepted, 1);
        assert_eq!(m.drops_ring_full, 1);
    }
}
