//! Lab 09-01 — 5-byte TLS record header
//!
//! **WHY:** Record boundaries come before any decrypt decision.
//! **WORKED EXAMPLE:** type + legacy version + length.
//! **HARD MODE:** Wipe; rebuild `parse_tls_record_header`.
//! AUTHORIZED LAB ONLY — RFC 8446 framing; no plaintext.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TlsRecordHeader {
    pub content_type: u8,
    pub legacy_version: u16,
    pub length: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TlsParseError {
    Truncated,
    LengthExceedsBuffer,
}

pub fn parse_tls_record_header(buf: &[u8]) -> Result<TlsRecordHeader, TlsParseError> {
    if buf.len() < 5 {
        return Err(TlsParseError::Truncated);
    }
    let content_type = buf[0];
    let legacy_version = u16::from_be_bytes([buf[1], buf[2]]);
    let length = u16::from_be_bytes([buf[3], buf[4]]);
    if buf.len() < 5 + length as usize {
        return Err(TlsParseError::LengthExceedsBuffer);
    }
    Ok(TlsRecordHeader {
        content_type,
        legacy_version,
        length,
    })
}

pub fn record_fragment(buf: &[u8]) -> Result<&[u8], TlsParseError> {
    let h = parse_tls_record_header(buf)?;
    Ok(&buf[5..5 + h.length as usize])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_app_data_header() {
        let mut b = vec![0x17, 0x03, 0x03, 0x00, 0x04, 1, 2, 3, 4];
        let h = parse_tls_record_header(&b).unwrap();
        assert_eq!(h.content_type, 0x17);
        assert_eq!(h.length, 4);
        assert_eq!(record_fragment(&b).unwrap(), &[1, 2, 3, 4]);
        b.pop();
        assert_eq!(
            parse_tls_record_header(&b),
            Err(TlsParseError::LengthExceedsBuffer)
        );
    }
}
