//! Lab 14-01 — Partial frame assembly
//!
//! **WHY:** Production reads are partial; assemble until a full frame exists.
//! **WORKED EXAMPLE:** header then body across two reads.
//! **HARD MODE:** Rebuild assembler.

#[derive(Debug, Default)]
pub struct FrameAssembler { buf: Vec<u8> }

impl FrameAssembler {
    pub fn new() -> Self { Self::default() }
    pub fn push(&mut self, chunk: &[u8]) { self.buf.extend_from_slice(chunk); }
    pub fn next_frame(&mut self) -> Option<Vec<u8>> {
        if self.buf.len() < 4 { return None; }
        let len = u32::from_be_bytes([self.buf[0], self.buf[1], self.buf[2], self.buf[3]]) as usize;
        if self.buf.len() < 4 + len { return None; }
        let frame = self.buf[4..4+len].to_vec();
        self.buf.drain(0..4+len);
        Some(frame)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn assemble_across_reads() {
        let mut a = FrameAssembler::new();
        a.push(&[0, 0, 0, 3, b'a']);
        assert!(a.next_frame().is_none());
        a.push(b"bc");
        assert_eq!(a.next_frame().unwrap(), b"abc");
    }
}
