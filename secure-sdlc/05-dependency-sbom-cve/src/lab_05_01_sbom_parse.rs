//! Lab 05-01 — SBOM component parse
//!
//! **WHY:** You cannot gate what you cannot inventory — parse name/version/purl.
//! **WORKED EXAMPLE:** pkg:cargo/serde@1.0.0
//! **HARD MODE:** Rebuild parser from line-oriented SBOM fixtures.
//! DEFENSIVE ONLY — supply-chain phase.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Component {
    pub name: String,
    pub version: String,
    pub purl: String,
}

/// Parse a toy SBOM line: `name@version` or `name@version|purl`.
pub fn parse_line(line: &str) -> Option<Component> {
    let line = line.trim();
    if line.is_empty() || line.starts_with('#') {
        return None;
    }
    let (nv, purl_opt) = match line.split_once('|') {
        Some((nv, p)) => (nv, Some(p.trim().to_string())),
        None => (line, None),
    };
    let (name, version) = nv.split_once('@')?;
    let purl = purl_opt.unwrap_or_else(|| format!("pkg:generic/{name}@{version}"));
    Some(Component {
        name: name.into(),
        version: version.into(),
        purl,
    })
}

pub fn parse_sbom(doc: &str) -> Vec<Component> {
    doc.lines().filter_map(parse_line).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_with_purl() {
        let c = parse_line("serde@1.0.0|pkg:cargo/serde@1.0.0").unwrap();
        assert_eq!(c.purl, "pkg:cargo/serde@1.0.0");
    }

    #[test]
    fn parse_doc() {
        let doc = "# comment\nserde@1.0.0\nring@0.17.0|pkg:cargo/ring@0.17.0\n";
        let comps = parse_sbom(doc);
        assert_eq!(comps.len(), 2);
        assert!(comps[0].purl.starts_with("pkg:generic/serde@"));
    }
}
