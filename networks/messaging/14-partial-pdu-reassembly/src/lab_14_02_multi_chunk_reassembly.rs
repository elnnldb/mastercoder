//! Lab 14-02 — Multi-chunk PDU reassembly
//!
//! **WHY:** Append chunks until command_length is satisfied, then split.
//! **WORKED EXAMPLE:** Buffer + extract complete PDUs.
//! **HARD MODE:** Wipe; rebuild.

use crate::lab_14_01_need_more_bytes::{frame_status, FrameStatus};

#[derive(Debug, Default)]
pub struct Reassembler {
    buf: Vec<u8>,
}

impl Reassembler {
    pub fn push(&mut self, chunk: &[u8]) {
        self.buf.extend_from_slice(chunk);
    }

    pub fn next_pdu(&mut self) -> Result<Option<Vec<u8>>, &'static str> {
        match frame_status(&self.buf) {
            FrameStatus::NeedMore(_) => Ok(None),
            FrameStatus::ErrInvalid => Err("invalid length"),
            FrameStatus::Ready(len) => {
                let pdu: Vec<u8> = self.buf.drain(..len).collect();
                Ok(Some(pdu))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reassembles_across_chunks() {
        let mut r = Reassembler::default();
        let mut pdu = 18u32.to_be_bytes().to_vec();
        pdu.extend(std::iter::repeat(0xAB).take(14));
        r.push(&pdu[..5]);
        assert!(r.next_pdu().unwrap().is_none());
        r.push(&pdu[5..]);
        let out = r.next_pdu().unwrap().unwrap();
        assert_eq!(out, pdu);
        assert!(r.next_pdu().unwrap().is_none());
    }
}
