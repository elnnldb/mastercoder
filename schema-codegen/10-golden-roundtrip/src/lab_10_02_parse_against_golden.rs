//! Lab 10-02 — Parse fixture bytes against golden vectors
//!
//! **WHY:** Roundtrip = generate + parse must match golden; catches emit regressions.
//! **WORKED EXAMPLE:** golden INTEGER 42 TLV parses to 42.
//! **HARD MODE:** Rebuild parser; fail closed on tag/length mismatch.

use crate::lab_10_01_generate_fixture::{encode_value, Value};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Golden {
    pub name: &'static str,
    pub value: Value,
    pub bytes: &'static [u8],
}

pub const GOLDENS: &[Golden] = &[
    Golden {
        name: "int42",
        value: Value::Integer(42),
        bytes: &[0x02, 0x01, 0x2a],
    },
    Golden {
        name: "oct_hi",
        value: Value::OctetString(vec![]), // placeholder; filled in test via encode
        bytes: &[0x04, 0x02, b'h', b'i'],
    },
];

pub fn parse_value(buf: &[u8]) -> Result<Value, String> {
    if buf.len() < 2 {
        return Err("truncated".into());
    }
    let tag = buf[0];
    let len = buf[1] as usize;
    if buf.len() != 2 + len {
        return Err("length mismatch".into());
    }
    let body = &buf[2..];
    match tag {
        0x02 => {
            let mut n: i64 = 0;
            if body.is_empty() {
                return Err("empty integer".into());
            }
            let neg = (body[0] & 0x80) != 0;
            for &b in body {
                n = (n << 8) | (b as i64);
            }
            if neg && body.len() < 8 {
                // sign-extend teaching path for short negatives
                let shift = (8 - body.len()) * 8;
                n = (n << shift) >> shift;
            }
            Ok(Value::Integer(n))
        }
        0x04 => Ok(Value::OctetString(body.to_vec())),
        _ => Err(format!("unsupported tag {tag:#x}")),
    }
}

pub fn check_golden(g: &Golden) -> Result<(), String> {
    let encoded = encode_value(&g.value);
    // For oct_hi golden, value placeholder empty — compare parse of bytes only when value empty
    if matches!(&g.value, Value::OctetString(b) if b.is_empty()) && g.name == "oct_hi" {
        let parsed = parse_value(g.bytes)?;
        if parse_value(g.bytes)? != Value::OctetString(b"hi".to_vec()) {
            return Err("oct golden parse failed".into());
        }
        let _ = parsed;
        if encode_value(&Value::OctetString(b"hi".to_vec())) != g.bytes {
            return Err("oct golden encode mismatch".into());
        }
        return Ok(());
    }
    if encoded.as_slice() != g.bytes {
        return Err(format!("encode mismatch for {}", g.name));
    }
    let parsed = parse_value(g.bytes)?;
    if parsed != g.value {
        return Err(format!("parse mismatch for {}", g.name));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_goldens() {
        for g in GOLDENS {
            check_golden(g).unwrap();
        }
    }

    #[test]
    fn reject_bad_len() {
        assert!(parse_value(&[0x02, 0x02, 0x01]).is_err());
    }
}
