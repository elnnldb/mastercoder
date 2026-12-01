//! Lab 10-01 — Proof-of-work CAPTCHA sketch (modular target)
//!
//! **WHY:** PoW challenges raise bot cost without image CAPTCHAs.
//! **FIDELITY:** FNV-1a 64 toy digest — teaches issuance/verify interface.
//! Failure modes: difficulty-zero · nonce-overflow-budget · bad-stamp

pub fn fnv1a64(data: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in data {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

/// `difficulty` means digest must be divisible by 2^difficulty (approx leading zero bits).
pub fn pow_ok(stamp: &[u8], difficulty_bits: u32) -> Result<(), &'static str> {
    if difficulty_bits == 0 {
        return Err("difficulty-zero");
    }
    if difficulty_bits > 20 {
        return Err("difficulty-too-high");
    }
    if stamp.len() < 8 {
        return Err("bad-stamp");
    }
    let modulus = 1u64 << difficulty_bits;
    if fnv1a64(stamp) % modulus != 0 {
        return Err("insufficient-work");
    }
    Ok(())
}

pub fn mine(prefix: &[u8], difficulty_bits: u32, max_tries: u64) -> Result<u64, &'static str> {
    if difficulty_bits == 0 {
        return Err("difficulty-zero");
    }
    if max_tries == 0 {
        return Err("nonce-overflow-budget");
    }
    for nonce in 0..max_tries {
        let mut stamp = prefix.to_vec();
        stamp.extend_from_slice(&nonce.to_be_bytes());
        if pow_ok(&stamp, difficulty_bits).is_ok() {
            return Ok(nonce);
        }
    }
    Err("nonce-overflow-budget")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mines_low_diff() {
        let n = mine(b"chal", 10, 50_000).unwrap();
        let mut stamp = b"chal".to_vec();
        stamp.extend_from_slice(&n.to_be_bytes());
        assert!(pow_ok(&stamp, 10).is_ok());
        assert_eq!(pow_ok(&stamp, 12), Err("insufficient-work"));
    }

    #[test]
    fn rejects_zero_and_short() {
        assert_eq!(pow_ok(b"12345678", 0), Err("difficulty-zero"));
        assert_eq!(pow_ok(b"short", 4), Err("bad-stamp"));
        assert_eq!(mine(b"x", 8, 0), Err("nonce-overflow-budget"));
    }
}
