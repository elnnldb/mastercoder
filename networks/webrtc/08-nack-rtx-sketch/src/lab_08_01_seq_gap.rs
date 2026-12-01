//! Lab 08-01 — seq gap
//!
//! **WHY:** NACK starts from detecting sequence gaps.
//! **WORKED EXAMPLE:** List missing seqs between received.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / INTEROP ONLY — WebRTC sketches; no crypto forge / abuse.


pub fn missing_seqs(received: &[u16]) -> Vec<u16> {
    if received.is_empty() {
        return vec![];
    }
    let mut sorted = received.to_vec();
    sorted.sort_unstable();
    let mut missing = Vec::new();
    for w in sorted.windows(2) {
        let mut s = w[0].wrapping_add(1);
        while s != w[1] {
            missing.push(s);
            s = s.wrapping_add(1);
        }
    }
    missing
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gaps() {
        assert_eq!(missing_seqs(&[1, 2, 5]), vec![3, 4]);
        assert!(missing_seqs(&[1, 2, 3]).is_empty());
    }
}

