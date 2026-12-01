//! Lab 01-01 — ABI function selector (toy keccak façade)
//!
//! **WHY:** EVM calls dispatch on the first 4 bytes of keccak256(signature).
//! Here we use a documented **TOY CRYPTO** mixer (not production keccak).
//! **WORKED EXAMPLE:** `selector_from_sig("transfer(address,uint256)")` → 4 bytes;
//! short calldata → `CalldataTooShort`.
//! **HARD MODE:** Wipe; rebuild toy_digest + extract/compute selector.

/// TOY CRYPTO — FNV-1a xor-rotate mixer producing a 32-byte digest.
/// **Not** Ethereum keccak256. For lab façades only.
pub fn toy_digest(input: &[u8]) -> [u8; 32] {
    let mut state = [
        0xcbf2_9ce4_8422_2325u64,
        0x1000_0000_01b3u64,
        0x8422_2325_cbf2_9ce4u64,
        0x9e37_79b9_7f4a_7c15u64,
    ];
    for (i, &b) in input.iter().enumerate() {
        let lane = i % 4;
        state[lane] ^= (b as u64).wrapping_add((i as u64).wrapping_mul(0x1000193));
        state[lane] = state[lane].wrapping_mul(0x100000001b3);
        state[lane] = state[lane].rotate_left(17) ^ state[(lane + 1) % 4];
    }
    // final avalanche
    for i in 0..4 {
        state[i] ^= state[(i + 1) % 4].rotate_left(23);
        state[i] = state[i].wrapping_mul(0x85ebca6b);
    }
    let mut out = [0u8; 32];
    for (i, s) in state.iter().enumerate() {
        out[i * 8..(i + 1) * 8].copy_from_slice(&s.to_be_bytes());
    }
    out
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SelErr {
    CalldataTooShort { len: usize },
    EmptySignature,
}

/// First 4 bytes of calldata = selector.
pub fn selector_from_calldata(calldata: &[u8]) -> Result<[u8; 4], SelErr> {
    if calldata.len() < 4 {
        return Err(SelErr::CalldataTooShort {
            len: calldata.len(),
        });
    }
    let mut s = [0u8; 4];
    s.copy_from_slice(&calldata[..4]);
    Ok(s)
}

/// Compute selector = toy_digest(sig)[0..4].
pub fn selector_from_sig(sig: &str) -> Result<[u8; 4], SelErr> {
    if sig.trim().is_empty() {
        return Err(SelErr::EmptySignature);
    }
    let d = toy_digest(sig.as_bytes());
    Ok([d[0], d[1], d[2], d[3]])
}

/// Compatibility: Option form of calldata extract.
pub fn selector(calldata: &[u8]) -> Option<[u8; 4]> {
    selector_from_calldata(calldata).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_and_computes() {
        assert_eq!(
            selector_from_calldata(&[1, 2, 3, 4, 5]).unwrap(),
            [1, 2, 3, 4]
        );
        let s = selector_from_sig("transfer(address,uint256)").unwrap();
        assert_eq!(s.len(), 4);
        // stable across calls
        assert_eq!(s, selector_from_sig("transfer(address,uint256)").unwrap());
        assert_ne!(s, selector_from_sig("approve(address,uint256)").unwrap());
    }

    #[test]
    fn rejects_short_and_empty() {
        assert!(matches!(
            selector_from_calldata(&[1, 2]),
            Err(SelErr::CalldataTooShort { len: 2 })
        ));
        assert!(selector(&[1, 2]).is_none());
        assert!(matches!(
            selector_from_sig("  "),
            Err(SelErr::EmptySignature)
        ));
    }
}
