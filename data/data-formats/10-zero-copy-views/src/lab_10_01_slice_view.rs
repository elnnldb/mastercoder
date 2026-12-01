//! Lab 10-01 — Zero-copy slice view
//!
//! **WHY:** Avoid copying payload bytes when framing already owns the buffer.
//! **WORKED EXAMPLE:** view into frame payload without to_vec.
//! **HARD MODE:** Rebuild FrameView lifetime API.

#[derive(Debug, PartialEq, Eq)]
pub struct FrameView<'a> { pub payload: &'a [u8] }

pub fn view_payload(frame: &[u8]) -> Option<FrameView<'_>> {
    if frame.len() < 4 { return None; }
    let len = u32::from_be_bytes([frame[0], frame[1], frame[2], frame[3]]) as usize;
    if frame.len() < 4 + len { return None; }
    Some(FrameView { payload: &frame[4..4 + len] })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zero_copy() {
        let mut frame = vec![0, 0, 0, 3];
        frame.extend_from_slice(b"xyz");
        let v = view_payload(&frame).unwrap();
        assert_eq!(v.payload, b"xyz");
        assert_eq!(v.payload.as_ptr(), frame[4..].as_ptr());
    }
}
