//! Lab 09-01 — FIX SOH-separated tag=value parse
//!
//! **WHY:** FIX messages are `tag=value` fields separated by SOH (0x01).
//! **WORKED EXAMPLE:** Parse golden "8=FIX.4.2|35=D|…" (pipe stands in for SOH in tests).
//! **HARD MODE:** Wipe; rebuild — interop parser, not market abuse.

pub const SOH: u8 = 0x01;
pub const MAX_FIELDS: usize = 64;
pub const MAX_VALUE_LEN: usize = 128;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixField {
    pub tag: u32,
    pub value: String,
}

pub fn parse_fix(buf: &[u8]) -> Option<Vec<FixField>> {
    if buf.is_empty() {
        return None;
    }
    let mut fields = Vec::new();
    for part in buf.split(|&b| b == SOH) {
        if part.is_empty() {
            continue;
        }
        if fields.len() >= MAX_FIELDS {
            return None;
        }
        let s = std::str::from_utf8(part).ok()?;
        let (tag_s, val) = s.split_once('=')?;
        let tag: u32 = tag_s.parse().ok()?;
        if val.len() > MAX_VALUE_LEN {
            return None;
        }
        fields.push(FixField {
            tag,
            value: val.to_string(),
        });
    }
    if fields.is_empty() {
        None
    } else {
        Some(fields)
    }
}

pub fn field<'a>(fields: &'a [FixField], tag: u32) -> Option<&'a str> {
    fields.iter().find(|f| f.tag == tag).map(|f| f.value.as_str())
}

/// Test helper: pipe → SOH
pub fn from_pipe(s: &str) -> Vec<u8> {
    s.replace('|', "\u{0001}").into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_new_order_sketch() {
        let raw = from_pipe("8=FIX.4.2|35=D|49=SENDER|56=TARGET|11=oid-1|");
        let fields = parse_fix(&raw).unwrap();
        assert_eq!(field(&fields, 8), Some("FIX.4.2"));
        assert_eq!(field(&fields, 35), Some("D"));
        assert_eq!(field(&fields, 49), Some("SENDER"));
        assert_eq!(field(&fields, 56), Some("TARGET"));
    }

    #[test]
    fn rejects_oversize_value() {
        let big = format!("8=FIX.4.2|55={}|", "x".repeat(MAX_VALUE_LEN + 1));
        assert!(parse_fix(&from_pipe(&big)).is_none());
    }
}
