//! Lab 16-02 — Artifact layout
//!
//! **WHY:** Publishable crates need a predictable layout: README, LICENSE, CHANGELOG,
//! src/, Cargo.toml — REUSE / SPDX mindset for license files.
//! **WORKED EXAMPLE:** validate release directory checklist.
//! **HARD MODE:** rebuild; require LICENSE + CHANGELOG + README.

use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArtifactTree {
    pub paths: BTreeSet<String>,
}

impl ArtifactTree {
    pub fn from_paths(paths: &[&str]) -> Self {
        Self {
            paths: paths.iter().map(|p| (*p).to_string()).collect(),
        }
    }

    pub fn missing_required(&self) -> Vec<&'static str> {
        const REQ: &[&str] = &[
            "Cargo.toml",
            "README.md",
            "LICENSE",
            "CHANGELOG.md",
            "src/lib.rs",
        ];
        REQ.iter()
            .copied()
            .filter(|p| !self.paths.contains(*p))
            .collect()
    }

    pub fn has_spdx_in_cargo(&self, cargo_toml: &str) -> bool {
        cargo_toml.contains("license =")
            || cargo_toml.contains("license-file =")
            || self.paths.contains("LICENSE")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn complete_layout() {
        let t = ArtifactTree::from_paths(&[
            "Cargo.toml",
            "README.md",
            "LICENSE",
            "CHANGELOG.md",
            "src/lib.rs",
            "src/client.rs",
        ]);
        assert!(t.missing_required().is_empty());
        assert!(t.has_spdx_in_cargo("[package]\nname=\"x\"\n"));
    }

    #[test]
    fn detects_missing() {
        let t = ArtifactTree::from_paths(&["Cargo.toml", "src/lib.rs"]);
        let m = t.missing_required();
        assert!(m.contains(&"README.md"));
        assert!(m.contains(&"LICENSE"));
        assert!(m.contains(&"CHANGELOG.md"));
    }
}
