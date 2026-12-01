//! Lab 08-02 — nack list
//!
//! **WHY:** Gap → NACK list for RTX retransmission request.
//! **WORKED EXAMPLE:** Build nack seq list.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / INTEROP ONLY — WebRTC sketches; no crypto forge / abuse.


use crate::lab_08_01_seq_gap::missing_seqs;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Nack {
    pub seqs: Vec<u16>,
}

pub fn build_nack(received: &[u16]) -> Option<Nack> {
    let miss = missing_seqs(received);
    if miss.is_empty() {
        None
    } else {
        Some(Nack { seqs: miss })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nack_on_gap() {
        let n = build_nack(&[10, 12]).unwrap();
        assert_eq!(n.seqs, vec![11]);
        assert!(build_nack(&[10, 11]).is_none());
    }
}

