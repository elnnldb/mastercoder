//! Lab 09-01 — Header magic → carve start bound
//!
//! **WHY:** File carving begins at known header signatures.
//! **HARD MODE:** Find first magic offset in a synthetic blob.
//! AUTHORIZED FORENSICS / DEFENSE ONLY — synthetic fixtures; no live unauthorized acquisition; no malware samples; no exploit PoCs.

pub fn find_header(hay: &[u8], magic: &[u8]) -> Option<usize> {
    if magic.is_empty() || hay.len() < magic.len() {
        return None;
    }
    hay.windows(magic.len()).position(|w| w == magic)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_png_like() {
        let magic: &[u8] = &[0x89, b'P', b'N', b'G'];
        let mut blob = vec![0u8; 16];
        blob.extend_from_slice(magic);
        blob.extend_from_slice(b"....");
        assert_eq!(find_header(&blob, magic), Some(16));
    }
}
