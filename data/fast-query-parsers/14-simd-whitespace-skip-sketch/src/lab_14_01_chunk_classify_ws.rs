//! Lab 14-01 — Chunk classify whitespace
//!
//! **WHY:** SIMD mental model: classify bytes in chunks, then count/skip.
//! **WORKED EXAMPLE:** 8-byte bitmap of ASCII whitespace (portable).
//! **HARD MODE:** Wipe; rebuild classify_chunk8.

pub fn is_ascii_ws(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | b'\r' | b'\x0c')
}

/// Returns bitmask: bit i set => byte i is ASCII whitespace.
pub fn classify_chunk8(chunk: &[u8; 8]) -> u8 {
    let mut mask = 0u8;
    for (i, b) in chunk.iter().enumerate() {
        if is_ascii_ws(*b) {
            mask |= 1 << i;
        }
    }
    mask
}

pub fn count_ws_mask(mask: u8) -> u32 {
    mask.count_ones()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies() {
        let c = *b"a \tbc\nd ";
        let m = classify_chunk8(&c);
        assert_eq!(count_ws_mask(m), 4);
        assert!(m & (1 << 1) != 0);
        assert!(m & (1 << 0) == 0);
    }
}
