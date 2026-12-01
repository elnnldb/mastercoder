//! Lab 10-01 — Generate fixture bytes from a tiny IR + DER-ish TLV sketch
//!
//! **WHY:** Golden tests need deterministic fixture generation from schema IR.
//! **WORKED EXAMPLE:** INTEGER 0x2A → tag 0x02, len 1, value 0x2A.
//! **HARD MODE:** Rebuild universal INTEGER TLV emitter (teaching DER-shaped).

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Integer(i64),
    OctetString(Vec<u8>),
}

/// Teaching DER-shaped universal tags: INTEGER=0x02, OCTET STRING=0x04.
pub fn encode_value(v: &Value) -> Vec<u8> {
    match v {
        Value::Integer(n) => {
            let body = int_bytes(*n);
            let mut out = vec![0x02, body.len() as u8];
            out.extend_from_slice(&body);
            out
        }
        Value::OctetString(b) => {
            assert!(b.len() < 128, "teaching: short-form length only");
            let mut out = vec![0x04, b.len() as u8];
            out.extend_from_slice(b);
            out
        }
    }
}

fn int_bytes(n: i64) -> Vec<u8> {
    // minimal two's-complement big-endian (DER-ish teaching)
    if n == 0 {
        return vec![0];
    }
    let mut buf = n.to_be_bytes().to_vec();
    // strip leading redundant sign bytes
    while buf.len() > 1 {
        if n >= 0 && buf[0] == 0x00 && (buf[1] & 0x80) == 0 {
            buf.remove(0);
        } else if n < 0 && buf[0] == 0xff && (buf[1] & 0x80) != 0 {
            buf.remove(0);
        } else {
            break;
        }
    }
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integer_42() {
        assert_eq!(encode_value(&Value::Integer(42)), vec![0x02, 0x01, 0x2a]);
    }

    #[test]
    fn octet_hi() {
        assert_eq!(
            encode_value(&Value::OctetString(b"hi".to_vec())),
            vec![0x04, 0x02, b'h', b'i']
        );
    }
}
