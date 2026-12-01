//! Lab 19-03 — OPTIONAL presence bitmap (OER/COER SEQUENCE sketch)
//!
//! **WHY:** OER encodes OPTIONAL presence as a preamble bit map, then fields in order (X.696).
//! **WORKED EXAMPLE:** 3 optionals, only #0 and #2 present → bits `101xxxxx` in first octet.
//! **HARD MODE:** Rebuild pack/unpack; pad to full octets.

#[derive(Debug, PartialEq, Eq)]
pub enum BitmapError {
    TooManyFlags,
    Truncated,
    InvalidPadding,
}

/// Pack OPTIONAL presence flags into an octet-aligned bitmap (MSB first within each octet).
pub fn pack_presence(flags: &[bool]) -> Result<Vec<u8>, BitmapError> {
    if flags.len() > 64 {
        return Err(BitmapError::TooManyFlags);
    }
    if flags.is_empty() {
        return Ok(vec![]);
    }
    let nbytes = (flags.len() + 7) / 8;
    let mut out = vec![0u8; nbytes];
    for (i, &present) in flags.iter().enumerate() {
        if present {
            let byte = i / 8;
            let bit = 7 - (i % 8);
            out[byte] |= 1 << bit;
        }
    }
    Ok(out)
}

/// Unpack `n_flags` presence bits from `buf` (ignores unused trailing bits, which must be zero under COER teaching rule).
pub fn unpack_presence(buf: &[u8], n_flags: usize) -> Result<Vec<bool>, BitmapError> {
    if n_flags == 0 {
        return Ok(vec![]);
    }
    let nbytes = (n_flags + 7) / 8;
    if buf.len() < nbytes {
        return Err(BitmapError::Truncated);
    }
    let mut flags = Vec::with_capacity(n_flags);
    for i in 0..n_flags {
        let byte = i / 8;
        let bit = 7 - (i % 8);
        flags.push((buf[byte] & (1 << bit)) != 0);
    }
    // Unused bits in last octet must be zero (COER-style teaching check)
    let used_in_last = n_flags % 8;
    if used_in_last != 0 {
        let mask = (1u8 << (8 - used_in_last)) - 1;
        if buf[nbytes - 1] & mask != 0 {
            return Err(BitmapError::InvalidPadding);
        }
    }
    Ok(flags)
}

/// Encode a tiny teaching SEQUENCE: fixed uint8 `id`, then optional uint8 `code`.
/// Layout: presence bitmap (1 octet) ‖ id ‖ [code if present].
pub fn encode_seq_id_opt_code(id: u8, code: Option<u8>) -> Vec<u8> {
    let mut out = pack_presence(&[code.is_some()]).unwrap();
    out.push(id);
    if let Some(c) = code {
        out.push(c);
    }
    out
}

pub fn decode_seq_id_opt_code(buf: &[u8]) -> Result<(u8, Option<u8>), BitmapError> {
    if buf.len() < 2 {
        return Err(BitmapError::Truncated);
    }
    let flags = unpack_presence(&buf[..1], 1)?;
    let id = buf[1];
    if flags[0] {
        if buf.len() < 3 {
            return Err(BitmapError::Truncated);
        }
        Ok((id, Some(buf[2])))
    } else {
        Ok((id, None))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pack_three_flags() {
        let bits = pack_presence(&[true, false, true]).unwrap();
        assert_eq!(bits, vec![0b1010_0000]);
        assert_eq!(unpack_presence(&bits, 3).unwrap(), vec![true, false, true]);
    }

    #[test]
    fn reject_nonzero_padding() {
        // only 1 flag, but low bits set
        assert_eq!(
            unpack_presence(&[0b1000_0001], 1),
            Err(BitmapError::InvalidPadding)
        );
    }

    #[test]
    fn seq_roundtrip() {
        let enc = encode_seq_id_opt_code(7, Some(9));
        assert_eq!(enc, vec![0b1000_0000, 7, 9]);
        assert_eq!(decode_seq_id_opt_code(&enc).unwrap(), (7, Some(9)));

        let enc2 = encode_seq_id_opt_code(7, None);
        assert_eq!(enc2, vec![0b0000_0000, 7]);
        assert_eq!(decode_seq_id_opt_code(&enc2).unwrap(), (7, None));
    }
}
