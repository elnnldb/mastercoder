//! Lab 04-02 — NOASSERTION / unknown
//!
//! **WHY:** Missing license must not silently become MIT.
//! **WORKED EXAMPLE:** Empty/unknown → SPDX NOASSERTION sentinel.
//! **HARD MODE:** Wipe; rebuild resolve_spdx.
//! DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.

use crate::lab_04_01_declared_to_spdx::to_spdx_id;

pub const NOASSERTION: &str = "NOASSERTION";

pub fn resolve_spdx(declared: &str) -> String {
    if declared.trim().is_empty() {
        return NOASSERTION.to_string();
    }
    to_spdx_id(declared)
        .unwrap_or(NOASSERTION)
        .to_string()
}

pub fn is_asserted(spdx: &str) -> bool {
    spdx != NOASSERTION && !spdx.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_and_unknown_noassertion() {
        assert_eq!(resolve_spdx(""), NOASSERTION);
        assert_eq!(resolve_spdx("???"), NOASSERTION);
        assert!(!is_asserted(&resolve_spdx("")));
    }

    #[test]
    fn known_asserted() {
        assert_eq!(resolve_spdx("MIT"), "MIT");
        assert!(is_asserted("MIT"));
    }
}
