//! Lab 03-02 — Encode submit_sm body sketch
//!
//! **WHY:** Wire body packs C-octets then length-prefixed short_message.
//! **WORKED EXAMPLE:** Minimal body: dest\\0 + sm_length + short_message.
//! **HARD MODE:** Wipe; rebuild encoder/parser.

use crate::lab_03_01_dest_short_message::SubmitSmCore;

pub fn encode_submit_body(core: &SubmitSmCore) -> Result<Vec<u8>, &'static str> {
    if core.destination_addr.is_empty() {
        return Err("empty destination_addr");
    }
    if core.short_message.len() > 254 {
        return Err("short_message too long");
    }
    let mut out = Vec::new();
    out.extend_from_slice(core.destination_addr.as_bytes());
    out.push(0);
    out.push(core.short_message.len() as u8);
    out.extend_from_slice(&core.short_message);
    Ok(out)
}

pub fn parse_submit_body(buf: &[u8]) -> Option<SubmitSmCore> {
    let nul = buf.iter().position(|&b| b == 0)?;
    let destination_addr = std::str::from_utf8(&buf[..nul]).ok()?.to_string();
    let i = nul + 1;
    if i >= buf.len() {
        return None;
    }
    let sm_len = buf[i] as usize;
    let start = i + 1;
    if start + sm_len > buf.len() {
        return None;
    }
    Some(SubmitSmCore {
        destination_addr,
        short_message: buf[start..start + sm_len].to_vec(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let c = SubmitSmCore {
            destination_addr: "447700900123".into(),
            short_message: b"ping".to_vec(),
        };
        let bytes = encode_submit_body(&c).unwrap();
        assert_eq!(parse_submit_body(&bytes), Some(c));
    }

    #[test]
    fn truncated_sm_fails() {
        assert!(parse_submit_body(b"1555\0\x05hi").is_none());
    }
}
