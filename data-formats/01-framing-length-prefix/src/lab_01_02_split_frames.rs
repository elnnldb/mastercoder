//! Lab 01-02 — Split stream into frames
//!
//! **WHY:** Real sockets deliver concatenated frames; split until NeedMore.
//! **WORKED EXAMPLE:** two frames in one buffer → two payloads.
//! **HARD MODE:** Rebuild splitter using decode_frame.

use crate::lab_01_01_u32be_frame::{decode_frame, FrameError};

pub fn split_frames(mut buf: &[u8]) -> Result<(Vec<Vec<u8>>, usize), FrameError> {
    let mut out = Vec::new();
    let mut consumed = 0usize;
    loop {
        match decode_frame(buf) {
            Ok((payload, used)) => {
                out.push(payload.to_vec());
                buf = &buf[used..];
                consumed += used;
            }
            Err(FrameError::Truncated) => break,
            Err(e) => return Err(e),
        }
    }
    Ok((out, consumed))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_01_01_u32be_frame::encode_frame;
    #[test]
    fn two_frames_plus_partial() {
        let mut stream = encode_frame(b"hi").unwrap();
        stream.extend(encode_frame(b"yo").unwrap());
        stream.extend_from_slice(&[0, 0, 0, 5, 1, 2]);
        let (frames, used) = split_frames(&stream).unwrap();
        assert_eq!(frames, vec![b"hi".to_vec(), b"yo".to_vec()]);
        assert_eq!(used, stream.len() - 6);
    }
}
