//! Lab 02-02 — Compat conflict detect
//!
//! **WHY:** Combining copyleft with proprietary outbound is a classic ship-blocker.
//! **WORKED EXAMPLE:** Matrix lookup of license pair → Compatible / Conflict.
//! **HARD MODE:** Wipe; rebuild Compat + detect_conflict.
//! DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Compat {
    Compatible,
    Conflict,
    Unknown,
}

fn normalize(id: &str) -> &str {
    id.trim()
}

pub fn detect_conflict(a: &str, b: &str) -> Compat {
    let (a, b) = (normalize(a), normalize(b));
    if a.is_empty() || b.is_empty() {
        return Compat::Unknown;
    }
    if a == b {
        return Compat::Compatible;
    }
    // Sketch matrix: GPL-3.0-only vs proprietary / Apache asymmetry as conflict for outbound proprietary.
    let pair = (a, b);
    match pair {
        ("MIT", "Apache-2.0") | ("Apache-2.0", "MIT") | ("MIT", "BSD-3-Clause") | ("BSD-3-Clause", "MIT") => {
            Compat::Compatible
        }
        ("GPL-3.0-only", "Proprietary") | ("Proprietary", "GPL-3.0-only") => Compat::Conflict,
        ("GPL-3.0-only", "Apache-2.0") | ("Apache-2.0", "GPL-3.0-only") => Compat::Conflict,
        ("CC-BY-4.0", "MIT") | ("MIT", "CC-BY-4.0") => Compat::Compatible,
        _ => Compat::Unknown,
    }
}

pub fn any_conflict(ids: &[&str]) -> bool {
    for i in 0..ids.len() {
        for j in (i + 1)..ids.len() {
            if detect_conflict(ids[i], ids[j]) == Compat::Conflict {
                return true;
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mit_apache_ok() {
        assert_eq!(detect_conflict("MIT", "Apache-2.0"), Compat::Compatible);
    }

    #[test]
    fn gpl_proprietary_conflicts() {
        assert_eq!(
            detect_conflict("GPL-3.0-only", "Proprietary"),
            Compat::Conflict
        );
        assert!(any_conflict(&["MIT", "GPL-3.0-only", "Proprietary"]));
    }
}
