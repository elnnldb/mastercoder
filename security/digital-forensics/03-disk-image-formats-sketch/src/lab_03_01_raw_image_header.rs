//! Lab 03-01 — Raw disk image header / metadata sketch
//!
//! **WHY:** Imaging models need size + sector + hash placeholders, not full codecs.
//! **HARD MODE:** Rebuild RawImageMeta validation.
//! AUTHORIZED FORENSICS / DEFENSE ONLY — synthetic fixtures; no live unauthorized acquisition; no malware samples; no exploit PoCs.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawImageMeta {
    pub media_label: String,
    pub byte_size: u64,
    pub sector_size: u32,
    pub sha256_hex: String,
}

pub fn validate_raw_meta(m: &RawImageMeta) -> bool {
    !m.media_label.is_empty()
        && m.byte_size > 0
        && (m.sector_size == 512 || m.sector_size == 4096)
        && m.sha256_hex.len() == 64
        && m.sha256_hex.chars().all(|c| c.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid() {
        assert!(validate_raw_meta(&RawImageMeta {
            media_label: "disk0".into(),
            byte_size: 512,
            sector_size: 512,
            sha256_hex: "ab".repeat(32),
        }));
    }

    #[test]
    fn rejects_bad_sector() {
        assert!(!validate_raw_meta(&RawImageMeta {
            media_label: "x".into(),
            byte_size: 1,
            sector_size: 100,
            sha256_hex: "ab".repeat(32),
        }));
    }
}
