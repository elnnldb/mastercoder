//! Lab 20-01 — PER OPTIONAL presence bitmap sketch
//!
//! **WHY:** PER (X.691) uses a bit preamble for OPTIONAL SEQUENCE fields — not BER tags.
//! **WORKED EXAMPLE:** flags `[true, false, true]` → bits `101` (plus alignment padding option).
//! **HARD MODE:** Rebuild; support aligned padding to full octet.

#[derive(Debug, PartialEq, Eq)]
pub enum PerError {
    Empty,
    Truncated,
}

/// Pack presence bits MSB-first into a bit buffer (as bytes, unused bits zero).
pub fn pack_preamble(flags: &[bool]) -> Result<Vec<u8>, PerError> {
    if flags.is_empty() {
        return Err(PerError::Empty);
    }
    let nbytes = (flags.len() + 7) / 8;
    let mut out = vec![0u8; nbytes];
    for (i, &f) in flags.iter().enumerate() {
        if f {
            out[i / 8] |= 1 << (7 - (i % 8));
        }
    }
    Ok(out)
}

/// ALIGNED PER teaching helper: after `n_bits`, pad to next octet boundary.
pub fn aligned_pad_bits(n_bits: usize) -> usize {
    let rem = n_bits % 8;
    if rem == 0 {
        0
    } else {
        8 - rem
    }
}

/// UPER: no pad.
pub fn unaligned_pad_bits(_n_bits: usize) -> usize {
    0
}

pub fn unpack_preamble(buf: &[u8], n_flags: usize) -> Result<Vec<bool>, PerError> {
    let need = (n_flags + 7) / 8;
    if buf.len() < need {
        return Err(PerError::Truncated);
    }
    let mut flags = Vec::with_capacity(n_flags);
    for i in 0..n_flags {
        let set = (buf[i / 8] & (1 << (7 - (i % 8)))) != 0;
        flags.push(set);
    }
    Ok(flags)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preamble_bits() {
        let p = pack_preamble(&[true, false, true]).unwrap();
        assert_eq!(p, vec![0b1010_0000]);
        assert_eq!(
            unpack_preamble(&p, 3).unwrap(),
            vec![true, false, true]
        );
    }

    #[test]
    fn aligned_vs_unaligned_pad() {
        assert_eq!(aligned_pad_bits(3), 5);
        assert_eq!(aligned_pad_bits(8), 0);
        assert_eq!(unaligned_pad_bits(3), 0);
    }
}
