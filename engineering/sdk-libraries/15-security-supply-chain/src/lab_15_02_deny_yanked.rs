//! Lab 15-02 — Deny yanked crates
//!
//! **WHY:** Yanked versions must not ship in SDK dependency graphs.
//! **WORKED EXAMPLE:** audit lockfile entries against a yanked set.
//! **HARD MODE:** rebuild; fail closed on any yanked hit.

use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct PackageId {
    pub name: String,
    pub version: String,
}

pub fn yanked_hits(
    locked: &[PackageId],
    yanked: &BTreeSet<PackageId>,
) -> Vec<PackageId> {
    locked.iter().filter(|p| yanked.contains(p)).cloned().collect()
}

pub fn audit_ok(locked: &[PackageId], yanked: &BTreeSet<PackageId>) -> Result<(), String> {
    let hits = yanked_hits(locked, yanked);
    if hits.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "yanked: {}",
            hits.iter()
                .map(|p| format!("{}@{}", p.name, p.version))
                .collect::<Vec<_>>()
                .join(",")
        ))
    }
}

pub fn index_yanked(rows: &[(&str, &str)]) -> BTreeSet<PackageId> {
    rows.iter()
        .map(|(n, v)| PackageId {
            name: (*n).into(),
            version: (*v).into(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn denies_yanked() {
        let locked = vec![
            PackageId {
                name: "serde".into(),
                version: "1.0.200".into(),
            },
            PackageId {
                name: "evil".into(),
                version: "0.1.0".into(),
            },
        ];
        let yanked = index_yanked(&[("evil", "0.1.0")]);
        assert!(audit_ok(&locked, &yanked).is_err());
        let clean = index_yanked(&[("evil", "0.0.1")]);
        assert!(audit_ok(&locked, &clean).is_ok());
    }
}
