//! Lab 04-01 — Declared → SPDX
//!
//! **WHY:** Policy engines speak SPDX ids, not free-text license blurb.
//! **WORKED EXAMPLE:** Map common declared strings to SPDX identifiers.
//! **HARD MODE:** Wipe; rebuild to_spdx_id.
//! DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.

pub fn to_spdx_id(declared: &str) -> Option<&'static str> {
    let d = declared.trim().to_ascii_lowercase();
    match d.as_str() {
        "mit" | "mit license" => Some("MIT"),
        "apache-2.0" | "apache 2.0" | "apache license 2.0" => Some("Apache-2.0"),
        "bsd-3-clause" | "bsd 3-clause" => Some("BSD-3-Clause"),
        "gpl-3.0" | "gpl-3.0-only" | "gnu gpl v3" => Some("GPL-3.0-only"),
        "isc" => Some("ISC"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_common() {
        assert_eq!(to_spdx_id("MIT License"), Some("MIT"));
        assert_eq!(to_spdx_id("Apache 2.0"), Some("Apache-2.0"));
        assert_eq!(to_spdx_id("GNU GPL v3"), Some("GPL-3.0-only"));
    }

    #[test]
    fn unknown_none() {
        assert_eq!(to_spdx_id("Custom EULA"), None);
    }
}
