//! Lab 10-01 — Event topic0 signature hash façade
//!
//! **WHY:** topic0 is keccak256(event signature). Indexed args fill topics 1–3.
//! We use **TOY CRYPTO** for the 32-byte digest (not production keccak).
//! **WORKED EXAMPLE:** `topic0("Transfer(address,address,uint256)")` → 32 bytes.
//! **HARD MODE:** Wipe; rebuild toy_digest + EventTopic0 builder.

/// TOY CRYPTO — FNV-style xor-rotate mixer. Not Ethereum keccak256.
pub fn toy_digest(input: &[u8]) -> [u8; 32] {
    let mut state = [
        0xcbf2_9ce4_8422_2325u64,
        0x1000_0000_01b3u64,
        0x8422_2325_cbf2_9ce4u64,
        0x9e37_79b9_7f4a_7c15u64,
    ];
    for (i, &b) in input.iter().enumerate() {
        let lane = i % 4;
        state[lane] ^= (b as u64).wrapping_mul(0x01000193);
        state[lane] = state[lane].wrapping_add(i as u64);
        state[lane] = state[lane].rotate_left(11) ^ state[(lane + 2) % 4];
    }
    let mut out = [0u8; 32];
    for (i, s) in state.iter().enumerate() {
        out[i * 8..(i + 1) * 8].copy_from_slice(&s.to_be_bytes());
    }
    out
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TopicErr {
    EmptySignature,
    BadTopic0Length(usize),
}

pub fn topic0(signature: &str) -> Result<[u8; 32], TopicErr> {
    if signature.trim().is_empty() {
        return Err(TopicErr::EmptySignature);
    }
    Ok(toy_digest(signature.as_bytes()))
}

pub fn topic0_ok(t: &[u8]) -> bool {
    t.len() == 32
}

pub fn validate_topic0(t: &[u8]) -> Result<[u8; 32], TopicErr> {
    if t.len() != 32 {
        return Err(TopicErr::BadTopic0Length(t.len()));
    }
    let mut a = [0u8; 32];
    a.copy_from_slice(t);
    Ok(a)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_stable_topic0() {
        let t = topic0("Transfer(address,address,uint256)").unwrap();
        assert!(topic0_ok(&t));
        assert_eq!(t, topic0("Transfer(address,address,uint256)").unwrap());
        assert_ne!(t, topic0("Approval(address,address,uint256)").unwrap());
        assert_eq!(validate_topic0(&t).unwrap(), t);
    }

    #[test]
    fn rejects_empty_and_bad_len() {
        assert!(matches!(topic0(""), Err(TopicErr::EmptySignature)));
        assert!(!topic0_ok(&[0u8; 16]));
        assert!(matches!(
            validate_topic0(&[0u8; 8]),
            Err(TopicErr::BadTopic0Length(8))
        ));
    }
}
