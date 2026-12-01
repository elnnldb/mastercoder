//! Lab 11-02 — AssetHandle registry
//!
//! **WHY:** Runtime code holds opaque handles, not raw paths.
//! **WORKED EXAMPLE:** Register bytes → handle; resolve.
//! **HARD MODE:** Wipe; rebuild registry.

use crate::lab_11_01_magic_validate::{validate_magic, AssetKind};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AssetHandle(pub u32);

#[derive(Debug, Default)]
pub struct AssetRegistry {
    next: u32,
    kinds: HashMap<AssetHandle, AssetKind>,
}

impl AssetRegistry {
    pub fn load(&mut self, bytes: &[u8]) -> Result<AssetHandle, &'static str> {
        let kind = validate_magic(bytes)?;
        let h = AssetHandle(self.next);
        self.next += 1;
        self.kinds.insert(h, kind);
        Ok(h)
    }

    pub fn kind(&self, h: AssetHandle) -> Option<AssetKind> {
        self.kinds.get(&h).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_and_resolves() {
        let mut r = AssetRegistry::default();
        let h = r.load(b"glTF\x02\x00\x00\x00").unwrap();
        assert_eq!(r.kind(h), Some(AssetKind::Glb));
        assert!(r.load(b"nope").is_err());
    }
}
