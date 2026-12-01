//! Lab 03-02 — Mapping storage slot = hash(key, base_slot) façade
//!
//! **WHY:** Solidity `mapping` slots are `keccak256(key . slot)`. We simulate with
//! **TOY CRYPTO** (not production keccak). Document collision risk of short hashes.
//! **WORKED EXAMPLE:** `mapping_slot_bytes(key, base)` differs for key=1 vs key=2.
//! **HARD MODE:** Wipe; rebuild toy hash + mapping_slot + collision note helper.

/// TOY CRYPTO — not keccak256. Xor-rotate mixer → 32-byte digest.
pub fn toy_digest(input: &[u8]) -> [u8; 32] {
    let mut state = [
        0xcbf2_9ce4_8422_2325u64,
        0x1000_0000_01b3u64,
        0x8422_2325_cbf2_9ce4u64,
        0x9e37_79b9_7f4a_7c15u64,
    ];
    for (i, &b) in input.iter().enumerate() {
        let lane = i % 4;
        state[lane] ^= (b as u64).wrapping_add((i as u64) << 8);
        state[lane] = state[lane].wrapping_mul(0x100000001b3);
        state[lane] = state[lane].rotate_left(19) ^ state[(lane + 3) % 4];
    }
    // final mix across lanes so short/similar inputs diverge
    for _ in 0..4 {
        for i in 0..4 {
            state[i] ^= state[(i + 1) % 4].rotate_left(7);
            state[i] = state[i].wrapping_mul(0xff51afd7ed558ccd);
            state[i] ^= state[i] >> 33;
        }
    }
    let mut out = [0u8; 32];
    for (i, s) in state.iter().enumerate() {
        out[i * 8..(i + 1) * 8].copy_from_slice(&s.to_le_bytes());
    }
    out
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MapSlotErr {
    EmptyKey,
}

/// Solidity-like: hash(abi.encode(key, base_slot)) truncated to u64 for the façade map.
pub fn mapping_slot(base: u64, key: u64) -> u64 {
    let mut buf = [0u8; 16];
    buf[..8].copy_from_slice(&key.to_be_bytes());
    buf[8..].copy_from_slice(&base.to_be_bytes());
    let d = toy_digest(&buf);
    u64::from_be_bytes(d[0..8].try_into().unwrap())
}

pub fn mapping_slot_bytes(base_slot: u64, key: &[u8]) -> Result<[u8; 32], MapSlotErr> {
    if key.is_empty() {
        return Err(MapSlotErr::EmptyKey);
    }
    let mut buf = Vec::with_capacity(key.len() + 8);
    buf.extend_from_slice(key);
    buf.extend_from_slice(&base_slot.to_be_bytes());
    Ok(toy_digest(&buf))
}

/// Collision note: truncating a 32-byte digest to u64 is a lab façade only —
/// real EVM uses the full 256-bit slot. Returns true when two keys collide in u64.
pub fn u64_slot_collision(base: u64, k1: u64, k2: u64) -> bool {
    k1 != k2 && mapping_slot(base, k1) == mapping_slot(base, k2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinct_keys_distinct_slots() {
        assert_ne!(mapping_slot(0, 1), mapping_slot(0, 2));
        assert_ne!(mapping_slot(0, 1), mapping_slot(1, 1));
        let a = mapping_slot_bytes(0, b"alice").unwrap();
        let b = mapping_slot_bytes(0, b"bob").unwrap();
        assert_ne!(a, b);
        assert_eq!(a, mapping_slot_bytes(0, b"alice").unwrap());
        // sample a few keys — toy hash should separate them after final mix
        for k in 0..32u64 {
            for j in (k + 1)..32u64 {
                assert_ne!(
                    mapping_slot(0, k),
                    mapping_slot(0, j),
                    "collision {k} vs {j}"
                );
            }
        }
    }

    #[test]
    fn empty_key_and_collision_api() {
        assert!(matches!(
            mapping_slot_bytes(0, b""),
            Err(MapSlotErr::EmptyKey)
        ));
        // same key never reported as collision
        assert!(!u64_slot_collision(0, 5, 5));
        // different keys almost never collide in practice for toy hash; API still callable
        let _ = u64_slot_collision(0, 1, 2);
    }
}
