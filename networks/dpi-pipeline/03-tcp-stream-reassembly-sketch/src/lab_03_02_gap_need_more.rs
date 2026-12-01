//! Lab 03-02 — Seq gap → NeedMore; no invent
//!
//! **WHY:** Filling holes with zeros invents attacker-controlled semantics.
//! **WORKED EXAMPLE:** Gap returns NeedMore; stream unchanged.
//! **HARD MODE:** Wipe; rebuild gap behavior.
//! AUTHORIZED LAB ONLY — never invent payload for gaps.

use crate::lab_03_01_seq_contiguous::{ReasmResult, Reassembler};

pub fn push_or_wait(r: &mut Reassembler, seq: u32, payload: &[u8]) -> ReasmResult {
    r.push(seq, payload)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gap_does_not_invent() {
        let mut r = Reassembler::new(10);
        assert_eq!(push_or_wait(&mut r, 10, b"AA"), ReasmResult::Appended);
        let before = r.stream.clone();
        assert_eq!(push_or_wait(&mut r, 20, b"ZZ"), ReasmResult::NeedMore);
        assert_eq!(r.stream, before);
        assert_eq!(r.next_seq, 12);
        // still no invented bytes between 12..20
        assert!(!r.stream.iter().any(|&b| b == 0 && r.stream.len() > 2));
    }
}
