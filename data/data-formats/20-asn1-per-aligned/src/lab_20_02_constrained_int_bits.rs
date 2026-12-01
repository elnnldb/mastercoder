//! Lab 20-02 — Constrained INTEGER bit packing (PER sketch)
//!
//! **WHY:** PER range-encodes `INTEGER (lb..ub)` into ceil(log2(range)) bits (X.691).
//! **WORKED EXAMPLE:** `(0..7)` → 3 bits; value 5 → `101`.
//! **HARD MODE:** Rebuild; document ALIGNED pad after the field.

#[derive(Debug, PartialEq, Eq)]
pub enum PackError {
    OutOfRange,
    BadBounds,
}

/// Number of bits needed for inclusive range `lb..=ub`.
pub fn range_bits(lb: u32, ub: u32) -> Result<usize, PackError> {
    if ub < lb {
        return Err(PackError::BadBounds);
    }
    let range = (ub - lb) as u64 + 1;
    if range <= 1 {
        return Ok(0);
    }
    Ok((64 - (range - 1).leading_zeros()) as usize)
}

/// Pack `value` in `INTEGER (lb..ub)` into the low `range_bits` of a returned bit-string (left-aligned in bytes).
pub fn pack_constrained(lb: u32, ub: u32, value: u32) -> Result<(Vec<u8>, usize), PackError> {
    if value < lb || value > ub {
        return Err(PackError::OutOfRange);
    }
    let bits = range_bits(lb, ub)?;
    if bits == 0 {
        return Ok((vec![], 0));
    }
    let offset = (value - lb) as u64;
    let nbytes = (bits + 7) / 8;
    let mut out = vec![0u8; nbytes];
    // Place bits MSB-first starting at bit 0 of out[0]
    for i in 0..bits {
        let src_bit = bits - 1 - i;
        if (offset >> src_bit) & 1 == 1 {
            out[i / 8] |= 1 << (7 - (i % 8));
        }
    }
    Ok((out, bits))
}

pub fn unpack_constrained(lb: u32, ub: u32, buf: &[u8], bits: usize) -> Result<u32, PackError> {
    let expect = range_bits(lb, ub)?;
    if bits != expect {
        return Err(PackError::BadBounds);
    }
    if bits == 0 {
        return Ok(lb);
    }
    let need = (bits + 7) / 8;
    if buf.len() < need {
        return Err(PackError::OutOfRange);
    }
    let mut offset = 0u64;
    for i in 0..bits {
        let bit = (buf[i / 8] >> (7 - (i % 8))) & 1;
        offset = (offset << 1) | bit as u64;
    }
    Ok(lb + offset as u32)
}

/// After packing `bits` under ALIGNED PER, how many pad bits to the next octet?
pub fn aligned_trailing_pad(bits: usize) -> usize {
    let rem = bits % 8;
    if rem == 0 {
        0
    } else {
        8 - rem
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bits_for_0_to_7() {
        assert_eq!(range_bits(0, 7).unwrap(), 3);
    }

    #[test]
    fn pack_five() {
        let (buf, bits) = pack_constrained(0, 7, 5).unwrap();
        assert_eq!(bits, 3);
        assert_eq!(buf, vec![0b1010_0000]);
        assert_eq!(unpack_constrained(0, 7, &buf, 3).unwrap(), 5);
        assert_eq!(aligned_trailing_pad(3), 5); // ALIGNED would pad; UPER would not
    }

    #[test]
    fn out_of_range() {
        assert!(pack_constrained(0, 7, 8).is_err());
    }

    #[test]
    fn wider_range() {
        let (buf, bits) = pack_constrained(0, 255, 0xA5).unwrap();
        assert_eq!(bits, 8);
        assert_eq!(buf, vec![0xA5]);
        assert_eq!(aligned_trailing_pad(8), 0);
    }
}
