//! Lab 02-01 — Build PURL
//!
//! **WHY:** Cross-tool SCA identity needs Package URL (purl) strings.
//! **WORKED EXAMPLE:** cargo/npm → pkg:cargo/name@version / pkg:npm/name@version.
//! **HARD MODE:** Wipe; rebuild Eco + build_purl.
//! DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Eco {
    Cargo,
    Npm,
}

impl Eco {
    pub fn as_str(self) -> &'static str {
        match self {
            Eco::Cargo => "cargo",
            Eco::Npm => "npm",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PurlError {
    EmptyName,
    EmptyVersion,
}

pub fn build_purl(eco: Eco, name: &str, version: &str) -> Result<String, PurlError> {
    let name = name.trim();
    let version = version.trim();
    if name.is_empty() {
        return Err(PurlError::EmptyName);
    }
    if version.is_empty() {
        return Err(PurlError::EmptyVersion);
    }
    Ok(format!("pkg:{}/{}@{}", eco.as_str(), name, version))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_cargo_and_npm() {
        assert_eq!(
            build_purl(Eco::Cargo, "serde", "1.0.0").unwrap(),
            "pkg:cargo/serde@1.0.0"
        );
        assert_eq!(
            build_purl(Eco::Npm, "lodash", "4.17.21").unwrap(),
            "pkg:npm/lodash@4.17.21"
        );
    }

    #[test]
    fn rejects_empty() {
        assert_eq!(build_purl(Eco::Cargo, " ", "1"), Err(PurlError::EmptyName));
        assert_eq!(build_purl(Eco::Npm, "x", ""), Err(PurlError::EmptyVersion));
    }
}
