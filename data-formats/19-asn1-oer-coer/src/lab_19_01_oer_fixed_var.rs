//! Lab 19-01 — OER fixed vs variable length mental model
//!
//! **WHY:** OER (X.696) drops BER tags; size comes from constraints or a length determinant.
//! **WORKED EXAMPLE:** u8 range → 1 octet; open OCTET STRING → length + bytes.
//! **HARD MODE:** Rebuild encoders; explain when length prefix appears.

#[derive(Debug, PartialEq, Eq)]
pub enum OerError {
    OutOfRange,
    Truncated,
    BadLength,
}

/// Encode unsigned INTEGER constrained to `0..255` as one fixed OER octet.
pub fn oer_encode_uint8(v: u32) -> Result<Vec<u8>, OerError> {
    if v > 255 {
        return Err(OerError::OutOfRange);
    }
    Ok(vec![v as u8])
}

/// Encode unsigned INTEGER constrained to `0..65535` as two fixed big-endian octets.
pub fn oer_encode_uint16(v: u32) -> Result<Vec<u8>, OerError> {
    if v > 65535 {
        return Err(OerError::OutOfRange);
    }
    Ok(vec![(v >> 8) as u8, (v & 0xff) as u8])
}

/// OER-style length determinant (teaching subset):
/// - len < 128 → one octet
/// - else → `0x80 | n` + n big-endian length octets (n minimal, 1..=2 here)
pub fn oer_length_determinant(len: usize) -> Result<Vec<u8>, OerError> {
    if len < 128 {
        return Ok(vec![len as u8]);
    }
    if len <= 0xff {
        return Ok(vec![0x81, len as u8]);
    }
    if len <= 0xffff {
        return Ok(vec![0x82, (len >> 8) as u8, (len & 0xff) as u8]);
    }
    Err(OerError::BadLength)
}

/// Variable-length OCTET STRING: length determinant ‖ contents.
pub fn oer_encode_octet_string(data: &[u8]) -> Result<Vec<u8>, OerError> {
    let mut out = oer_length_determinant(data.len())?;
    out.extend_from_slice(data);
    Ok(out)
}

pub fn oer_decode_octet_string(buf: &[u8]) -> Result<(&[u8], usize), OerError> {
    if buf.is_empty() {
        return Err(OerError::Truncated);
    }
    let b0 = buf[0];
    let (len, hdr) = if b0 & 0x80 == 0 {
        (b0 as usize, 1)
    } else {
        let n = (b0 & 0x7f) as usize;
        if n == 0 || n > 2 || buf.len() < 1 + n {
            return Err(OerError::BadLength);
        }
        let mut len = 0usize;
        for i in 0..n {
            len = (len << 8) | buf[1 + i] as usize;
        }
        (len, 1 + n)
    };
    let end = hdr + len;
    if buf.len() < end {
        return Err(OerError::Truncated);
    }
    Ok((&buf[hdr..end], end))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_uints() {
        assert_eq!(oer_encode_uint8(5).unwrap(), vec![5]);
        assert_eq!(oer_encode_uint16(0x1234).unwrap(), vec![0x12, 0x34]);
        assert!(oer_encode_uint8(256).is_err());
    }

    #[test]
    fn variable_octet_string() {
        let enc = oer_encode_octet_string(b"ABC").unwrap();
        assert_eq!(enc, vec![0x03, b'A', b'B', b'C']);
        let (v, n) = oer_decode_octet_string(&enc).unwrap();
        assert_eq!(v, b"ABC");
        assert_eq!(n, 4);
    }

    #[test]
    fn long_length_determinant() {
        let data = vec![0xAA; 200];
        let enc = oer_encode_octet_string(&data).unwrap();
        assert_eq!(&enc[..2], &[0x81, 0xC8]);
        let (v, _) = oer_decode_octet_string(&enc).unwrap();
        assert_eq!(v.len(), 200);
    }
}
