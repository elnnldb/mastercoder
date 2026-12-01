//! Lab 02-02 — Calldata minimum length for static args
//!
//! **WHY:** Before decoding N static ABI words, require `4 + N*32` bytes.
//! Truncated payloads are a common foot-gun in hand-rolled ABI parsers.
//! **WORKED EXAMPLE:** `min_calldata(2) == 68`; validate then decode both words.
//! **HARD MODE:** Wipe; rebuild min_len + validate_static + multi-word decode.

use crate::lab_02_01_word::{decode_u256, DecodeErr};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LenErr {
    TooShort { need: usize, got: usize },
    ZeroArgsWithBody,
    Decode(DecodeErr),
}

/// Minimum calldata length for `n_args` static 32-byte words (+ 4-byte selector).
pub fn min_calldata(n_args: usize) -> usize {
    4usize.saturating_add(n_args.saturating_mul(32))
}

pub fn validate_static(calldata: &[u8], n_args: usize) -> Result<(), LenErr> {
    let need = min_calldata(n_args);
    if calldata.len() < need {
        return Err(LenErr::TooShort {
            need,
            got: calldata.len(),
        });
    }
    Ok(())
}

/// Decode `n_args` consecutive u256 words after validating length.
pub fn decode_static_u256s(calldata: &[u8], n_args: usize) -> Result<Vec<[u8; 32]>, LenErr> {
    validate_static(calldata, n_args)?;
    let mut out = Vec::with_capacity(n_args);
    for i in 0..n_args {
        out.push(decode_u256(calldata, i).map_err(LenErr::Decode)?);
    }
    Ok(out)
}

/// Exact-length policy: reject trailing junk beyond static layout.
pub fn validate_exact(calldata: &[u8], n_args: usize) -> Result<(), LenErr> {
    let need = min_calldata(n_args);
    if calldata.len() != need {
        return Err(LenErr::TooShort {
            need,
            got: calldata.len(),
        });
    }
    if n_args == 0 && calldata.len() > 4 {
        return Err(LenErr::ZeroArgsWithBody);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn min_len_and_decode() {
        assert_eq!(min_calldata(2), 68);
        assert_eq!(min_calldata(0), 4);
        let mut cd = vec![0u8; 68];
        cd[4 + 31] = 1;
        cd[4 + 32 + 31] = 2;
        let words = decode_static_u256s(&cd, 2).unwrap();
        assert_eq!(words[0][31], 1);
        assert_eq!(words[1][31], 2);
        assert!(validate_exact(&cd, 2).is_ok());
    }

    #[test]
    fn rejects_truncated_and_mismatch() {
        let cd = vec![0u8; 40];
        assert!(matches!(
            validate_static(&cd, 2),
            Err(LenErr::TooShort { need: 68, got: 40 })
        ));
        assert!(decode_static_u256s(&cd, 2).is_err());
        let long = vec![0u8; 70];
        assert!(validate_exact(&long, 2).is_err());
    }
}
