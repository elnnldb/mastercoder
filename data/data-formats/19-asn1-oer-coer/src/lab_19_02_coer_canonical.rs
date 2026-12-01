//! Lab 19-02 — COER canonical constraints (deterministic)
//!
//! **WHY:** COER is to OER what DER is to BER — uniqueness for signatures (X.696).
//! **WORKED EXAMPLE:** non-shortest length determinant rejected under COER mode.
//! **HARD MODE:** Rebuild checks; state the DER parallel in one sentence.

use crate::lab_19_01_oer_fixed_var::OerError;

#[derive(Debug, PartialEq, Eq)]
pub enum CoerError {
    Oer(OerError),
    NonCanonicalLength,
    NonMinimalInteger,
}

impl From<OerError> for CoerError {
    fn from(e: OerError) -> Self {
        CoerError::Oer(e)
    }
}

/// COER: length determinant must use the shortest form (teaching rule).
pub fn coer_length_ok(len_octets: &[u8]) -> Result<usize, CoerError> {
    if len_octets.is_empty() {
        return Err(CoerError::Oer(OerError::Truncated));
    }
    let b0 = len_octets[0];
    if b0 & 0x80 == 0 {
        return Ok(b0 as usize);
    }
    let n = (b0 & 0x7f) as usize;
    if n == 0 || n > 2 || len_octets.len() < 1 + n {
        return Err(CoerError::Oer(OerError::BadLength));
    }
    if len_octets[1] == 0 {
        return Err(CoerError::NonCanonicalLength);
    }
    let mut len = 0usize;
    for i in 0..n {
        len = (len << 8) | len_octets[1 + i] as usize;
    }
    let min_n = if len < 128 {
        0
    } else if len <= 0xff {
        1
    } else {
        2
    };
    if n != min_n {
        return Err(CoerError::NonCanonicalLength);
    }
    Ok(len)
}

/// Teaching COER INTEGER for unconstrained signed: reject leading 0x00 when high bit of next is 0.
pub fn coer_integer_contents_ok(contents: &[u8]) -> Result<(), CoerError> {
    if contents.is_empty() {
        return Err(CoerError::NonMinimalInteger);
    }
    if contents.len() >= 2 && contents[0] == 0x00 && contents[1] & 0x80 == 0 {
        return Err(CoerError::NonMinimalInteger);
    }
    if contents.len() >= 2 && contents[0] == 0xFF && contents[1] & 0x80 != 0 {
        return Err(CoerError::NonMinimalInteger);
    }
    Ok(())
}

/// Compare uniqueness goals (documentation helper used in tests).
pub fn uniqueness_parallel() -> (&'static str, &'static str) {
    ("DER restricts BER for unique TLV", "COER restricts OER for unique octets")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortest_length_accepted() {
        assert_eq!(coer_length_ok(&[0x05]).unwrap(), 5);
        assert_eq!(coer_length_ok(&[0x81, 0x80]).unwrap(), 128);
    }

    #[test]
    fn reject_non_shortest_like_der() {
        assert_eq!(
            coer_length_ok(&[0x81, 0x05]),
            Err(CoerError::NonCanonicalLength)
        );
    }

    #[test]
    fn integer_minimal() {
        coer_integer_contents_ok(&[0x01]).unwrap();
        assert_eq!(
            coer_integer_contents_ok(&[0x00, 0x01]),
            Err(CoerError::NonMinimalInteger)
        );
    }

    #[test]
    fn parallel_stated() {
        let (der, coer) = uniqueness_parallel();
        assert!(der.contains("DER"));
        assert!(coer.contains("COER"));
    }
}
