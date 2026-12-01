//! Lab 01-01 — u32 BE length-prefix frame
//!
//! **WHY:** Length-prefix framing is the backbone of many binary protocols.
//! **WORKED EXAMPLE:** len=3 + b"abc" encodes/decodes.
//! **HARD MODE:** Rebuild encode/decode with overflow checks.

#[derive(Debug, PartialEq, Eq)]
pub enum FrameError { Truncated, TooLarge }

pub fn encode_frame(payload: &[u8]) -> Result<Vec<u8>, FrameError> {
    if payload.len() > u32::MAX as usize { return Err(FrameError::TooLarge); }
    let mut out = Vec::with_capacity(4 + payload.len());
    out.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    out.extend_from_slice(payload);
    Ok(out)
}

pub fn decode_frame(buf: &[u8]) -> Result<(&[u8], usize), FrameError> {
    if buf.len() < 4 { return Err(FrameError::Truncated); }
    let len = u32::from_be_bytes([buf[0], buf[1], buf[2], buf[3]]) as usize;
    if buf.len() < 4 + len { return Err(FrameError::Truncated); }
    Ok((&buf[4..4 + len], 4 + len))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip() {
        let enc = encode_frame(b"abc").unwrap();
        let (payload, used) = decode_frame(&enc).unwrap();
        assert_eq!(payload, b"abc");
        assert_eq!(used, enc.len());
    }
    #[test]
    fn truncated() {
        assert!(matches!(decode_frame(&[0, 0, 0, 2, 1]), Err(FrameError::Truncated)));
    }
}
