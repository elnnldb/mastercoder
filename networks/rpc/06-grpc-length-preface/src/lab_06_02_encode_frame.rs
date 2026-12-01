//! Lab 06-02 — Encode gRPC length-prefaced frame
//!
//! **WHY:** Length mismatches desync the HTTP/2 DATA stream.
//! **WORKED EXAMPLE:** Encode then parse round-trip; reject oversize.
//! **HARD MODE:** Wipe; rebuild encode_grpc_frame.
//! Host façade — framing only; not a full gRPC stack.

use crate::lab_06_01_parse_frame::parse_grpc_frame;

pub fn encode_grpc_frame(compressed: bool, message: &[u8]) -> Result<Vec<u8>, &'static str> {
    if message.len() > u32::MAX as usize {
        return Err("too-large");
    }
    let mut out = Vec::with_capacity(5 + message.len());
    out.push(if compressed { 1 } else { 0 });
    out.extend_from_slice(&(message.len() as u32).to_be_bytes());
    out.extend_from_slice(message);
    Ok(out)
}

pub fn encode_bounded(
    compressed: bool,
    message: &[u8],
    max_msg: u32,
) -> Result<Vec<u8>, &'static str> {
    if message.len() as u32 > max_msg {
        return Err("oversize");
    }
    encode_grpc_frame(compressed, message)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let enc = encode_grpc_frame(false, b"ping").unwrap();
        let f = parse_grpc_frame(&enc, 1024).unwrap();
        assert_eq!(f.message, b"ping");
        assert!(!f.compressed);
    }

    #[test]
    fn compressed_flag_and_bound() {
        let enc = encode_grpc_frame(true, b"x").unwrap();
        assert_eq!(enc[0], 1);
        assert!(parse_grpc_frame(&enc, 1024).unwrap().compressed);
        assert_eq!(encode_bounded(false, b"abcdef", 4), Err("oversize"));
        assert!(encode_bounded(false, b"ab", 4).is_ok());
    }
}
