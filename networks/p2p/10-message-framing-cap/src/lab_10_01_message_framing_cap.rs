//! Lab 10-01 — Length-prefixed frame parse
//!
//! **WHY:** Uncapped lengths enable memory bombs.
//! **WORKED EXAMPLE:** Multi-case fail-closed gates.
//! **HARD MODE:** Wipe; rebuild from tests only.
//! Host façade — defensive only; no live network/browser automation.


pub fn decode_frame(buf: &[u8], max_payload: u32) -> Result<&[u8], &'static str> {
    if buf.len() < 4 {
        return Err("short");
    }
    let len = u32::from_be_bytes([buf[0], buf[1], buf[2], buf[3]]) as usize;
    if len as u32 > max_payload {
        return Err("oversize");
    }
    if buf.len() < 4 + len {
        return Err("truncated");
    }
    Ok(&buf[4..4 + len])
}


/// Operator hint for fail-closed error codes (façade only).
pub fn hint_for(code: &str) -> &'static str {
    match code {
        "empty" | "zero-cap" | "too-many" | "too-long" | "short" | "truncated" => "check-input-bounds",
        "flood" | "stale" | "banned" | "sybil" | "low-diversity" => "deny-peer",
        "oversize" | "bucket-full" | "full" | "at-cap" => "enforce-cap",
        _ => "unknown-fail-closed",
    }
}

pub fn deny_unknown_hint(code: &str) -> bool {
    hint_for(code) == "unknown-fail-closed"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses() {
        let mut b = vec![0, 0, 0, 2, b'h', b'i'];
        assert_eq!(decode_frame(&b, 1024).unwrap(), b"hi");
        b[3] = 3;
        assert_eq!(decode_frame(&b, 1024), Err("truncated"));
    }

    #[test]
    fn oversize() {
        let b = [0, 0, 16, 0];
        assert_eq!(decode_frame(&b, 100), Err("oversize"));
    }
    #[test]
    fn operator_hints() {
        assert_eq!(hint_for("empty"), "check-input-bounds");
        assert_eq!(hint_for("flood"), "deny-peer");
        assert!(deny_unknown_hint("not-a-real-code"));
    }

}
