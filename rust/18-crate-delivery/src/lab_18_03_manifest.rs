//! Lab 18-03 — Manifest hygiene
//!
//! # Learn the hard way
//!
//! `cargo publish --dry-run` before you ship. license/readme/exclude/docs.rs
//! are part of the product.

use std::collections::HashMap;

pub fn manifest_checklist() -> HashMap<&'static str, String> {
    let mut m = HashMap::new();
    m.insert(
        "license",
        "Set an SPDX license (MIT OR Apache-2.0) so crates.io and consumers are clear.".into(),
    );
    m.insert(
        "readme",
        "Point Cargo.toml readme at README.md so docs.rs and crates.io render it.".into(),
    );
    m.insert(
        "exclude",
        "exclude = [\"/tests/fixtures\", \".git*\"] so you do not ship junk into the crate tarball.".into(),
    );
    m.insert(
        "docs_rs",
        "Ensure docs.rs builds with default features; document feature flags in the crate root.".into(),
    );
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checklist() {
        let m = manifest_checklist();
        let cases: &[(&str, &[&str])] = &[
            ("license", &["mit", "apache", "license", "spdx"]),
            ("readme", &["readme", "docs", "crate", "docs.rs"]),
            ("exclude", &["exclude", "target", "git", "test", "fixture"]),
            ("docs_rs", &["docs.rs", "feature", "default", "document"]),
        ];
        for (k, cues) in cases {
            let s = m.get(k).unwrap_or_else(|| panic!("missing {k}"));
            assert!(s.len() >= 20, "{k} too short");
            let lower = s.to_lowercase();
            assert!(cues.iter().any(|c| lower.contains(c)), "{k}: {s:?}");
        }
    }
}
