//! Lab 06-01 — SBOM component parse
//!
//! **WHY:** Know what you ship — parse component name/version/purl.
//! **WORKED EXAMPLE:** pkg:pypi/requests@2.31.0
//! **HARD MODE:** Rebuild parser from cyclonedx-like dicts.
//! DEFENSIVE ONLY.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Component {
    pub name: String,
    pub version: String,
    pub purl: String,
}

pub fn parse_component(name: &str, version: &str, purl: Option<&str>) -> Component {
    let purl = purl
        .map(str::to_string)
        .unwrap_or_else(|| format!("pkg:generic/{name}@{version}"));
    Component {
        name: name.into(),
        version: version.into(),
        purl,
    }
}

pub fn parse_sbom(components: &[(&str, &str, Option<&str>)]) -> Vec<Component> {
    components
        .iter()
        .map(|(n, v, p)| parse_component(n, v, *p))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse() {
        let comps = parse_sbom(&[
            ("requests", "2.31.0", Some("pkg:pypi/requests@2.31.0")),
            ("local", "1.0", None),
        ]);
        assert_eq!(comps[0].purl, "pkg:pypi/requests@2.31.0");
        assert!(comps[1].purl.starts_with("pkg:generic/local@"));
    }
}
