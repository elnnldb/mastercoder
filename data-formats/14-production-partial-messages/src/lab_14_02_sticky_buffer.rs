//! Lab 14-02 — Sticky buffer across reads
//!
//! **WHY:** Leftover bytes must stick across read loops.
//! **WORKED EXAMPLE:** two frames with a leftover byte retained.
//! **HARD MODE:** Rebuild sticky buffer loop.

use crate::lab_14_01_partial_frame::FrameAssembler;

pub fn drain_all(a: &mut FrameAssembler) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    while let Some(f) = a.next_frame() { out.push(f); }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sticky() {
        let mut a = FrameAssembler::new();
        // frame "hi" + start of next header
        a.push(&[0,0,0,2, b'h', b'i', 0,0]);
        let got = drain_all(&mut a);
        assert_eq!(got, vec![b"hi".to_vec()]);
        a.push(&[0, 1, b'x']);
        assert_eq!(drain_all(&mut a), vec![b"x".to_vec()]);
    }
}
