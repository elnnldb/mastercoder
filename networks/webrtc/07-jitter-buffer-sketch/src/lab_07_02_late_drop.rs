//! Lab 07-02 — late drop
//!
//! **WHY:** Packets older than playout horizon are dropped.
//! **WORKED EXAMPLE:** Drop if seq + max_late < next_expected.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / INTEROP ONLY — WebRTC sketches; no crypto forge / abuse.


use crate::lab_07_01_jitter_reorder::Packet;

pub fn should_drop_late(next_expected: u16, p: &Packet, max_late: u16) -> bool {
    // sketch: if packet seq is behind next_expected by more than max_late
    next_expected.wrapping_sub(p.seq) > max_late && p.seq < next_expected
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drops_late() {
        let p = Packet {
            seq: 1,
            payload: "x".into(),
        };
        assert!(should_drop_late(10, &p, 5));
        assert!(!should_drop_late(10, &Packet { seq: 8, payload: "y".into() }, 5));
    }
}

