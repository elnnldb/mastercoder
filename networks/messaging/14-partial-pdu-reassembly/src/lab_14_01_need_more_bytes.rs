//! Lab 14-01 — need-more-bytes by command_length
//!
//! **WHY:** TCP streams fragment SMPP PDUs; parsers must wait for full length.
//! **WORKED EXAMPLE:** Inspect first 4 bytes; return NeedMore or Ready.
//! **HARD MODE:** Wipe; rebuild.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameStatus {
    NeedMore(usize),
    Ready(usize),
    ErrInvalid,
}

pub fn frame_status(buf: &[u8]) -> FrameStatus {
    if buf.len() < 4 {
        return FrameStatus::NeedMore(4 - buf.len());
    }
    let len = u32::from_be_bytes([buf[0], buf[1], buf[2], buf[3]]) as usize;
    if len < 16 {
        return FrameStatus::ErrInvalid;
    }
    if buf.len() < len {
        FrameStatus::NeedMore(len - buf.len())
    } else {
        FrameStatus::Ready(len)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waits_for_header_then_body() {
        assert_eq!(frame_status(&[0x00, 0x00]), FrameStatus::NeedMore(2));
        let mut buf = 20u32.to_be_bytes().to_vec();
        assert_eq!(frame_status(&buf), FrameStatus::NeedMore(16));
        buf.extend(std::iter::repeat(0).take(16));
        assert_eq!(frame_status(&buf), FrameStatus::Ready(20));
    }

    #[test]
    fn rejects_short_declared_len() {
        assert_eq!(frame_status(&15u32.to_be_bytes()), FrameStatus::ErrInvalid);
    }
}
