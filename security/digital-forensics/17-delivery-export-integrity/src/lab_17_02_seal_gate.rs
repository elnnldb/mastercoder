//! Lab 17-02 — Export seal gate
//!
//! **WHY:** Packages seal only when authority + manifest + custody checks pass.
//! **HARD MODE:** Fail-closed seal decision.
//! AUTHORIZED FORENSICS / DEFENSE ONLY — synthetic fixtures; no live unauthorized acquisition; no malware samples; no exploit PoCs.

use super::lab_17_01_hash_manifest::ManifestEntry;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SealDecision {
    Sealed,
    Rejected,
}

pub fn seal_export(
    authority_ok: bool,
    custody_ok: bool,
    entries: &[ManifestEntry],
) -> SealDecision {
    if !authority_ok || !custody_ok || entries.is_empty() {
        return SealDecision::Rejected;
    }
    if entries.iter().any(|e| e.sha256_hex.len() != 64) {
        return SealDecision::Rejected;
    }
    SealDecision::Sealed
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::lab_17_01_hash_manifest::entry_for;

    #[test]
    fn seal_requires_all() {
        let ents = vec![entry_for("a", b"x")];
        assert_eq!(seal_export(true, true, &ents), SealDecision::Sealed);
        assert_eq!(seal_export(false, true, &ents), SealDecision::Rejected);
        assert_eq!(seal_export(true, true, &[]), SealDecision::Rejected);
    }
}
