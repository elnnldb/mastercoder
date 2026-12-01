//! Lab 12-01 — Reject invalid frames
//!
//! **WHY:** Garbage inputs must fail closed, not partially accept.
//! **WORKED EXAMPLE:** huge claimed length / short buffer → error.
//! **HARD MODE:** Rebuild validator with max frame size.

#[derive(Debug, PartialEq, Eq)]
pub enum FrameError { Truncated, TooLarge, Empty }

pub fn decode_checked(buf: &[u8], max_payload: usize) -> Result<&[u8], FrameError> {
    if buf.len() < 4 { return Err(FrameError::Truncated); }
    let len = u32::from_be_bytes([buf[0], buf[1], buf[2], buf[3]]) as usize;
    if len == 0 { return Err(FrameError::Empty); }
    if len > max_payload { return Err(FrameError::TooLarge); }
    if buf.len() < 4 + len { return Err(FrameError::Truncated); }
    Ok(&buf[4..4 + len])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects() {
        assert_eq!(decode_checked(&[0,0,0,1], 8), Err(FrameError::Truncated));
        assert_eq!(decode_checked(&[0,0,1,0, 0], 8), Err(FrameError::TooLarge));
        assert_eq!(decode_checked(&[0,0,0,0], 8), Err(FrameError::Empty));
    }
    #[test]
    fn ok() {
        assert_eq!(decode_checked(&[0,0,0,2, b'o', b'k'], 8).unwrap(), b"ok");
    }
}
