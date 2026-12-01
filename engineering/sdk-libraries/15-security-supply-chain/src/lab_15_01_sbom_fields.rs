//! Lab 15-01 — SBOM fields
//!
//! **WHY:** Published SDKs need SBOM-ready component identity (SPDX / CycloneDX mindset).
//! **WORKED EXAMPLE:** Component record + required field validation.
//! **HARD MODE:** rebuild; require license + PURL.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Component {
    pub name: String,
    pub version: String,
    pub license_spdx: Option<String>,
    pub purl: Option<String>,
    pub checksum_sha256: Option<String>,
}

pub fn required_gaps(c: &Component) -> Vec<&'static str> {
    let mut gaps = Vec::new();
    if c.name.is_empty() {
        gaps.push("name");
    }
    if c.version.is_empty() {
        gaps.push("version");
    }
    if c.license_spdx.as_ref().map(|s| s.is_empty()).unwrap_or(true) {
        gaps.push("license_spdx");
    }
    if c.purl.as_ref().map(|s| s.is_empty()).unwrap_or(true) {
        gaps.push("purl");
    }
    gaps
}

pub fn purl_crate(name: &str, version: &str) -> String {
    format!("pkg:cargo/{name}@{version}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sbom_ready() {
        let c = Component {
            name: "acme-sdk".into(),
            version: "1.2.3".into(),
            license_spdx: Some("MIT OR Apache-2.0".into()),
            purl: Some(purl_crate("acme-sdk", "1.2.3")),
            checksum_sha256: Some("abc".into()),
        };
        assert!(required_gaps(&c).is_empty());
        assert!(c.purl.unwrap().starts_with("pkg:cargo/"));
    }

    #[test]
    fn gaps_listed() {
        let c = Component {
            name: "x".into(),
            version: "".into(),
            license_spdx: None,
            purl: None,
            checksum_sha256: None,
        };
        let g = required_gaps(&c);
        assert!(g.contains(&"version"));
        assert!(g.contains(&"license_spdx"));
        assert!(g.contains(&"purl"));
    }
}
