//! TCP reassembly lab — AUTHORIZED LAB ONLY; never invent gap bytes.

#[derive(Debug, Default)]
pub struct Stream { pub next: u32, pub data: Vec<u8> }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Out { Ok, NeedMore }

impl Stream {
    pub fn push(&mut self, seq: u32, payload: &[u8]) -> Out {
        if seq == self.next {
            self.data.extend_from_slice(payload);
            self.next = self.next.wrapping_add(payload.len() as u32);
            Out::Ok
        } else {
            Out::NeedMore
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gap_no_invent() {
        let mut s = Stream { next: 1, data: vec![] };
        assert_eq!(s.push(1, b"ab"), Out::Ok);
        let n = s.data.len();
        assert_eq!(s.push(10, b"zz"), Out::NeedMore);
        assert_eq!(s.data.len(), n);
    }
}
