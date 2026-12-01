//! Lab 11-01 — Magic-byte validate
//!
//! **WHY:** Asset IR pipelines reject unknown containers early.
//! **WORKED EXAMPLE:** glTF JSON vs GLB magic checks (sketch).
//! **HARD MODE:** Wipe; rebuild sniffers.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetKind {
    GltfJson,
    Glb,
    Unknown,
}

pub fn sniff(bytes: &[u8]) -> AssetKind {
    if bytes.starts_with(b"glTF") {
        // GLB magic 'glTF' (0x46546C67 little-endian ASCII)
        AssetKind::Glb
    } else if bytes.starts_with(b"{") {
        // very rough JSON glTF hint
        if bytes.windows(7).any(|w| w == b"\"asset\"") {
            AssetKind::GltfJson
        } else {
            AssetKind::Unknown
        }
    } else {
        AssetKind::Unknown
    }
}

pub fn validate_magic(bytes: &[u8]) -> Result<AssetKind, &'static str> {
    match sniff(bytes) {
        AssetKind::Unknown => Err("unknown magic"),
        k => Ok(k),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sniffs_glb_and_json() {
        assert_eq!(sniff(b"glTF\x02\x00\x00\x00"), AssetKind::Glb);
        let json = br#"{"asset":{"version":"2.0"}}"#;
        assert_eq!(validate_magic(json).unwrap(), AssetKind::GltfJson);
        assert!(validate_magic(b"PNG").is_err());
    }
}
