//! Lab 11-02 — Upgrade advice
//!
//! **WHY:** Tickets need a concrete next safe version sketch.
//! **WORKED EXAMPLE:** First catalog version > current that is marked safe.
//! **HARD MODE:** Wipe; rebuild suggest_upgrade.
//! DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionRow {
    pub version: String,
    pub safe: bool,
}

fn parse_tuple(v: &str) -> Vec<u64> {
    v.split('.')
        .filter_map(|p| p.parse().ok())
        .collect()
}

fn greater(a: &str, b: &str) -> bool {
    let (a, b) = (parse_tuple(a), parse_tuple(b));
    let n = a.len().max(b.len());
    for i in 0..n {
        let x = a.get(i).copied().unwrap_or(0);
        let y = b.get(i).copied().unwrap_or(0);
        if x != y {
            return x > y;
        }
    }
    false
}

pub fn suggest_upgrade(current: &str, catalog: &[VersionRow]) -> Option<String> {
    catalog
        .iter()
        .filter(|r| r.safe && greater(&r.version, current))
        .map(|r| r.version.clone())
        .next()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_safe() {
        let cat = [
            VersionRow {
                version: "1.0.0".into(),
                safe: true,
            },
            VersionRow {
                version: "1.1.0".into(),
                safe: false,
            },
            VersionRow {
                version: "1.2.0".into(),
                safe: true,
            },
        ];
        assert_eq!(suggest_upgrade("1.0.0", &cat), Some("1.2.0".into()));
        assert_eq!(suggest_upgrade("2.0.0", &cat), None);
    }
}
