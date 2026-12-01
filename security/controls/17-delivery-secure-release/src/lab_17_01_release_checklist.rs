//! Lab 17-01 — Secure release checklist
//!
//! **WHY:** Releases need security sign-off items checked.
//! **WORKED EXAMPLE:** missing SBOM → cannot ship.
//! **HARD MODE:** Rebuild checklist evaluator.
//! DEFENSIVE ONLY.

#[derive(Debug, Clone)]
pub struct ReleaseCandidate {
    pub has_sbom: bool,
    pub has_changelog: bool,
    pub secrets_scanned: bool,
    pub critical_cves: u32,
    pub signed: bool,
}

pub fn blockers(rc: &ReleaseCandidate) -> Vec<&'static str> {
    let mut b = Vec::new();
    if !rc.has_sbom {
        b.push("sbom");
    }
    if !rc.has_changelog {
        b.push("changelog");
    }
    if !rc.secrets_scanned {
        b.push("secrets_scan");
    }
    if rc.critical_cves > 0 {
        b.push("critical_cves");
    }
    if !rc.signed {
        b.push("signature");
    }
    b
}

pub fn can_ship(rc: &ReleaseCandidate) -> bool {
    blockers(rc).is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn ship() {
        let ok = ReleaseCandidate {
            has_sbom: true,
            has_changelog: true,
            secrets_scanned: true,
            critical_cves: 0,
            signed: true,
        };
        assert!(can_ship(&ok));
        let bad = ReleaseCandidate {
            has_sbom: false,
            has_changelog: true,
            secrets_scanned: true,
            critical_cves: 1,
            signed: true,
        };
        let set: HashSet<_> = blockers(&bad).into_iter().collect();
        assert!(set.contains("sbom") && set.contains("critical_cves"));
    }
}
