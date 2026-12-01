//! Lab 15-01 — need-more-bytes across protocol shapes
//!
//! **WHY:** SMTP/NATS/STOMP/Kafka all fragment on streams; unify status enum.
//! **WORKED EXAMPLE:** Length-prefixed and line-framed NeedMore/Ready/Err.
//! **HARD MODE:** Wipe; rebuild.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameStatus {
    NeedMore(usize),
    Ready(usize),
    ErrInvalid,
}

pub fn length_prefixed_status(buf: &[u8], min_len: usize, max_len: usize) -> FrameStatus {
    if buf.len() < 4 {
        return FrameStatus::NeedMore(4 - buf.len());
    }
    let len = u32::from_be_bytes([buf[0], buf[1], buf[2], buf[3]]) as usize;
    if len < min_len || len > max_len {
        return FrameStatus::ErrInvalid;
    }
    if buf.len() < len {
        FrameStatus::NeedMore(len - buf.len())
    } else {
        FrameStatus::Ready(len)
    }
}

pub fn line_framed_status(buf: &[u8], max_line: usize) -> FrameStatus {
    if buf.len() > max_line {
        return FrameStatus::ErrInvalid;
    }
    if let Some(i) = buf.windows(2).position(|w| w == b"\r\n") {
        FrameStatus::Ready(i + 2)
    } else if let Some(i) = buf.iter().position(|&b| b == b'\n') {
        FrameStatus::Ready(i + 1)
    } else {
        FrameStatus::NeedMore(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn length_prefixed() {
        assert_eq!(length_prefixed_status(&[0, 0], 8, 64), FrameStatus::NeedMore(2));
        let mut buf = 12u32.to_be_bytes().to_vec();
        assert_eq!(length_prefixed_status(&buf, 8, 64), FrameStatus::NeedMore(8));
        buf.extend(std::iter::repeat(0).take(8));
        assert_eq!(length_prefixed_status(&buf, 8, 64), FrameStatus::Ready(12));
        assert_eq!(
            length_prefixed_status(&4u32.to_be_bytes(), 8, 64),
            FrameStatus::ErrInvalid
        );
    }

    #[test]
    fn line_framed() {
        assert_eq!(line_framed_status(b"PING", 64), FrameStatus::NeedMore(1));
        assert_eq!(line_framed_status(b"PING\r\n", 64), FrameStatus::Ready(6));
    }
}
