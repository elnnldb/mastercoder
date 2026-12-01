//! Lab 03-01 — purl list
//!
//! **WHY:** SBOMs start as package-URL inventories.
//! **WORKED EXAMPLE:** Build a purl list from (type, name, version).
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / AUTHORIZED LAB ONLY — supply-chain policy sketches.


#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Package {
    pub typ: String,
    pub name: String,
    pub version: String,
}

pub fn to_purl(p: &Package) -> String {
    format!("pkg:{}/{}@{}", p.typ, p.name, p.version)
}

pub fn generate_purls(pkgs: &[Package]) -> Vec<String> {
    pkgs.iter().map(to_purl).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn purl_shape() {
        let p = Package {
            typ: "cargo".into(),
            name: "serde".into(),
            version: "1.0.0".into(),
        };
        assert_eq!(to_purl(&p), "pkg:cargo/serde@1.0.0");
    }

    #[test]
    fn list_generate() {
        let pkgs = vec![
            Package { typ: "cargo".into(), name: "a".into(), version: "1".into() },
            Package { typ: "npm".into(), name: "b".into(), version: "2".into() },
        ];
        assert_eq!(generate_purls(&pkgs).len(), 2);
    }
}

