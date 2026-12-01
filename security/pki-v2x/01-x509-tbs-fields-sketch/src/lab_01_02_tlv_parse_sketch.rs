//! Lab 01-02 — Invented TLV parse sketch
//!
//! **WHY:** Real DER is TLV; a tiny invented format trains the eye without deps.
//! **WORKED EXAMPLE:** Tag-length-value: tag 0x02 = INTEGER serial bytes.
//! **HARD MODE:** Wipe; rebuild parse_tlv + extract_serial alone.
//! DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tlv {
    pub tag: u8,
    pub value: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    Truncated,
    BadLength,
    WrongTag,
}

/// Synthetic TLV: [tag][len][value...] — len is a single byte (0..=255).
pub fn parse_tlv(bytes: &[u8]) -> Result<Tlv, ParseError> {
    if bytes.len() < 2 {
        return Err(ParseError::Truncated);
    }
    let tag = bytes[0];
    let len = bytes[1] as usize;
    if bytes.len() < 2 + len {
        return Err(ParseError::Truncated);
    }
    Ok(Tlv {
        tag,
        value: bytes[2..2 + len].to_vec(),
    })
}

const TAG_INTEGER: u8 = 0x02;

pub fn extract_serial(bytes: &[u8]) -> Result<Vec<u8>, ParseError> {
    let tlv = parse_tlv(bytes)?;
    if tlv.tag != TAG_INTEGER {
        return Err(ParseError::WrongTag);
    }
    if tlv.value.is_empty() {
        return Err(ParseError::BadLength);
    }
    Ok(tlv.value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_serial_fixture() {
        // Invented: INTEGER(0x02) len=3 value=01 9A FF
        let fixture = [0x02u8, 0x03, 0x01, 0x9A, 0xFF];
        assert_eq!(extract_serial(&fixture).unwrap(), vec![0x01, 0x9A, 0xFF]);
    }

    #[test]
    fn truncated_fails() {
        assert_eq!(parse_tlv(&[0x02, 0x03, 0x01]), Err(ParseError::Truncated));
    }

    #[test]
    fn wrong_tag_fails() {
        let fixture = [0x04u8, 0x01, 0xAB]; // OCTET STRING-ish
        assert_eq!(extract_serial(&fixture), Err(ParseError::WrongTag));
    }
}
