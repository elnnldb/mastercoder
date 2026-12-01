//! Lab 15-02 — Multi-chunk reassembly
//!
//! **WHY:** Append stream chunks until a complete frame is available.
//! **WORKED EXAMPLE:** Reassembler for length-prefixed frames with cap.
//! **HARD MODE:** Wipe; rebuild.

use crate::lab_15_01_need_more_bytes::{length_prefixed_status, FrameStatus};

pub const MAX_FRAME: usize = 256;

#[derive(Debug, Default)]
pub struct Reassembler {
    buf: Vec<u8>,
}

impl Reassembler {
    pub fn push(&mut self, chunk: &[u8]) -> Result<(), &'static str> {
        if self.buf.len().saturating_add(chunk.len()) > MAX_FRAME * 2 {
            return Err("buffer overflow");
        }
        self.buf.extend_from_slice(chunk);
        Ok(())
    }

    pub fn next_frame(&mut self) -> Result<Option<Vec<u8>>, &'static str> {
        match length_prefixed_status(&self.buf, 8, MAX_FRAME) {
            FrameStatus::NeedMore(_) => Ok(None),
            FrameStatus::ErrInvalid => Err("invalid frame"),
            FrameStatus::Ready(len) => {
                let frame: Vec<u8> = self.buf.drain(..len).collect();
                Ok(Some(frame))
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
        let mut frame = 10u32.to_be_bytes().to_vec();
        frame.extend(std::iter::repeat(0x11).take(6));
        r.push(&frame[..3]).unwrap();
        assert!(r.next_frame().unwrap().is_none());
        r.push(&frame[3..]).unwrap();
        assert_eq!(r.next_frame().unwrap().unwrap(), frame);
        assert!(r.next_frame().unwrap().is_none());
    }
}
