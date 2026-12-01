//! Lab 16-01 — Trust store version pin
//!
//! **WHY:** Unpinned trust-store swaps enable silent root replacement.
//! **WORKED EXAMPLE:** Accept store only if version == pinned.
//! **HARD MODE:** Wipe; rebuild pin_check alone.
//! DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrustStoreMeta {
    pub version: u32,
    pub root_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PinError {
    VersionMismatch { expected: u32, got: u32 },
    EmptyRoots,
}

pub fn pin_check(store: &TrustStoreMeta, pinned_version: u32) -> Result<(), PinError> {
    if store.root_ids.is_empty() {
        return Err(PinError::EmptyRoots);
    }
    if store.version != pinned_version {
        return Err(PinError::VersionMismatch {
            expected: pinned_version,
            got: store.version,
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pin_ok() {
        let s = TrustStoreMeta {
            version: 3,
            root_ids: vec!["root-a".into()],
        };
        assert!(pin_check(&s, 3).is_ok());
    }

    #[test]
    fn mismatch() {
        let s = TrustStoreMeta {
            version: 4,
            root_ids: vec!["root-a".into()],
        };
        assert_eq!(
            pin_check(&s, 3),
            Err(PinError::VersionMismatch {
                expected: 3,
                got: 4
            })
        );
    }
}
