//! Lab 02-01 — Static ABI word decode (u256 / address / bytes4)
//!
//! **WHY:** ABI static args sit at 32-byte word offsets after the 4-byte selector.
//! OOB reads must reject; addresses live in the low 20 bytes of a word.
//! **WORKED EXAMPLE:** calldata `[sel|word0]` → `decode_u256(0)` reads word0.
//! **HARD MODE:** Wipe; rebuild word_at + typed decoders with OOB errors.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeErr {
    CalldataTooShort { need: usize, got: usize },
    IndexOutOfBounds { index: usize, words: usize },
    InvalidAddressPadding,
}

fn word_start(index: usize) -> usize {
    4 + index * 32
}

/// Raw 32-byte word at static arg index.
pub fn word_at(calldata: &[u8], index: usize) -> Result<[u8; 32], DecodeErr> {
    let start = word_start(index);
    let need = start + 32;
    if calldata.len() < need {
        return Err(DecodeErr::CalldataTooShort {
            need,
            got: calldata.len(),
        });
    }
    let words = calldata.len().saturating_sub(4) / 32;
    if index >= words && calldata.len() < need {
        return Err(DecodeErr::IndexOutOfBounds { index, words });
    }
    let mut w = [0u8; 32];
    w.copy_from_slice(&calldata[start..start + 32]);
    Ok(w)
}

pub fn decode_u256(calldata: &[u8], index: usize) -> Result<[u8; 32], DecodeErr> {
    word_at(calldata, index)
}

/// Address = low 20 bytes; high 12 must be zero.
pub fn decode_address(calldata: &[u8], index: usize) -> Result<[u8; 20], DecodeErr> {
    let w = word_at(calldata, index)?;
    if w[..12].iter().any(|&b| b != 0) {
        return Err(DecodeErr::InvalidAddressPadding);
    }
    let mut a = [0u8; 20];
    a.copy_from_slice(&w[12..32]);
    Ok(a)
}

/// bytes4 = high 4 bytes of the word; remaining must be zero.
pub fn decode_bytes4(calldata: &[u8], index: usize) -> Result<[u8; 4], DecodeErr> {
    let w = word_at(calldata, index)?;
    if w[4..].iter().any(|&b| b != 0) {
        return Err(DecodeErr::InvalidAddressPadding);
    }
    Ok([w[0], w[1], w[2], w[3]])
}

/// Compatibility Option API.
pub fn arg_u256_word(calldata: &[u8], index: usize) -> Option<[u8; 32]> {
    decode_u256(calldata, index).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pack(sel: [u8; 4], words: &[[u8; 32]]) -> Vec<u8> {
        let mut v = sel.to_vec();
        for w in words {
            v.extend_from_slice(w);
        }
        v
    }

    #[test]
    fn decodes_u256_and_address() {
        let mut w0 = [0u8; 32];
        w0[31] = 7;
        let mut w1 = [0u8; 32];
        w1[31] = 0xaa;
        w1[30] = 0xbb;
        let cd = pack([1, 2, 3, 4], &[w0, w1]);
        assert_eq!(decode_u256(&cd, 0).unwrap()[31], 7);
        let addr = decode_address(&cd, 1).unwrap();
        assert_eq!(addr[19], 0xaa);
        assert_eq!(addr[18], 0xbb);
        assert_eq!(arg_u256_word(&cd, 0).unwrap()[31], 7);
    }

    #[test]
    fn rejects_oob_and_bad_padding() {
        let cd = vec![0u8; 4 + 16];
        assert!(matches!(
            word_at(&cd, 0),
            Err(DecodeErr::CalldataTooShort { .. })
        ));
        let mut bad = [0u8; 32];
        bad[0] = 1; // high byte set → not a clean address
        let cd2 = pack([0; 4], &[bad]);
        assert!(matches!(
            decode_address(&cd2, 0),
            Err(DecodeErr::InvalidAddressPadding)
        ));
    }
}
