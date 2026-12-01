//! Lab 03-01 — PoW leading-zero difficulty on digest bytes
//!
//! **WHY:** Difficulty here means the digest must start with N zero nibbles
//! (hex) / leading zero bits. Under-target checks gate block acceptance.
//! **WORKED EXAMPLE:** digest `0000abcd...` meets difficulty 4; `0001...` fails.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PowErr {
    EmptyDigest,
    OddHexLen,
    InvalidHex,
    InsufficientWork {
        required_leading_zero_nibbles: u32,
        actual: u32,
    },
    DifficultyZero,
}

/// Count leading zero nibbles in a lowercase/uppercase hex digest string.
pub fn leading_zero_nibbles(digest_hex: &str) -> Result<u32, PowErr> {
    if digest_hex.is_empty() {
        return Err(PowErr::EmptyDigest);
    }
    if digest_hex.len() % 2 != 0 {
        return Err(PowErr::OddHexLen);
    }
    let mut count = 0u32;
    for c in digest_hex.chars() {
        match c {
            '0' => count += 1,
            '1'..='9' | 'a'..='f' | 'A'..='F' => break,
            _ => return Err(PowErr::InvalidHex),
        }
    }
    // Ensure remaining chars are hex (quick scan).
    if !digest_hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(PowErr::InvalidHex);
    }
    Ok(count)
}

/// True iff digest meets `required` leading zero nibbles.
pub fn meets_difficulty(digest_hex: &str, required: u32) -> Result<(), PowErr> {
    if required == 0 {
        return Err(PowErr::DifficultyZero);
    }
    let actual = leading_zero_nibbles(digest_hex)?;
    if actual >= required {
        Ok(())
    } else {
        Err(PowErr::InsufficientWork {
            required_leading_zero_nibbles: required,
            actual,
        })
    }
}

/// Compare digest as big-endian bytes against a target of `required` zero nibbles
/// (equivalent check used by some façades).
pub fn under_nibble_target(digest_hex: &str, required: u32) -> Result<(), PowErr> {
    meets_difficulty(digest_hex, required)
}

pub fn digest_bytes_from_hex(digest_hex: &str) -> Result<Vec<u8>, PowErr> {
    if digest_hex.is_empty() {
        return Err(PowErr::EmptyDigest);
    }
    if digest_hex.len() % 2 != 0 {
        return Err(PowErr::OddHexLen);
    }
    let mut out = Vec::with_capacity(digest_hex.len() / 2);
    let bytes = digest_hex.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let hi = hex_val(bytes[i])?;
        let lo = hex_val(bytes[i + 1])?;
        out.push((hi << 4) | lo);
        i += 2;
    }
    Ok(out)
}

fn hex_val(b: u8) -> Result<u8, PowErr> {
    match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(b - b'a' + 10),
        b'A'..=b'F' => Ok(b - b'A' + 10),
        _ => Err(PowErr::InvalidHex),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_sufficient_leading_zeros() {
        meets_difficulty("0000abcd", 4).unwrap();
        under_nibble_target("000000ff", 6).unwrap();
        assert_eq!(leading_zero_nibbles("000abc00").unwrap(), 3);
        assert_eq!(digest_bytes_from_hex("00ff").unwrap(), vec![0x00, 0xff]);
    }

    #[test]
    fn rejects_insufficient_and_malformed() {
        assert!(matches!(
            meets_difficulty("0001abcd", 4),
            Err(PowErr::InsufficientWork { actual: 3, .. })
        ));
        assert_eq!(meets_difficulty("00ff", 0), Err(PowErr::DifficultyZero));
        assert_eq!(leading_zero_nibbles(""), Err(PowErr::EmptyDigest));
        assert_eq!(leading_zero_nibbles("0"), Err(PowErr::OddHexLen));
        assert_eq!(leading_zero_nibbles("00zz"), Err(PowErr::InvalidHex));
        assert!(digest_bytes_from_hex("0g").is_err());
    }
}
