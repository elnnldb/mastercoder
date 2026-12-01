//! Lab 03-01 — Contiguous seq → append payload
//!
//! **WHY:** Reassembly must follow sequence numbers, not arrival order alone.
//! **WORKED EXAMPLE:** Equal next_seq appends; advances next_seq.
//! **HARD MODE:** Wipe; rebuild `Reassembler`.
//! AUTHORIZED LAB ONLY — FIDELITY sketch; not a full TCP stack.

#[derive(Debug, Default)]
pub struct Reassembler {
    pub next_seq: u32,
    pub stream: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReasmResult {
    Appended,
    NeedMore,
}

impl Reassembler {
    pub fn new(isn_plus_one: u32) -> Self {
        Self {
            next_seq: isn_plus_one,
            stream: Vec::new(),
        }
    }

    pub fn push(&mut self, seq: u32, payload: &[u8]) -> ReasmResult {
        if seq == self.next_seq {
            self.stream.extend_from_slice(payload);
            self.next_seq = self.next_seq.wrapping_add(payload.len() as u32);
            ReasmResult::Appended
        } else if seq > self.next_seq {
            ReasmResult::NeedMore
        } else {
            // old/duplicate — ignore for this sketch (no invent)
            ReasmResult::NeedMore
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appends_contiguous() {
        let mut r = Reassembler::new(100);
        assert_eq!(r.push(100, b"ab"), ReasmResult::Appended);
        assert_eq!(r.push(102, b"cd"), ReasmResult::Appended);
        assert_eq!(r.stream, b"abcd");
        assert_eq!(r.next_seq, 104);
    }
}
