//! Lab 07-02 — ext inode block pointer fields
//!
//! **WHY:** Direct block pointers locate file content on disk images.
//! **HARD MODE:** Extract first N direct block numbers from fixture.
//! AUTHORIZED FORENSICS / DEFENSE ONLY — synthetic fixtures; no live unauthorized acquisition; no malware samples; no exploit PoCs.

pub fn parse_direct_blocks(buf: &[u8], count: usize) -> Option<Vec<u32>> {
    let start = 40;
    if buf.len() < start + count * 4 || count > 12 {
        return None;
    }
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let o = start + i * 4;
        out.push(u32::from_le_bytes(buf[o..o + 4].try_into().ok()?));
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_three_blocks() {
        let mut buf = vec![0u8; 40 + 12 * 4];
        for (i, b) in [10u32, 11, 12].into_iter().enumerate() {
            buf[40 + i * 4..40 + i * 4 + 4].copy_from_slice(&b.to_le_bytes());
        }
        assert_eq!(parse_direct_blocks(&buf, 3), Some(vec![10, 11, 12]));
    }
}
