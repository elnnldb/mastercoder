//! Lab 03-02 — sbom gate
//!
//! **WHY:** Consume SBOM: deny unknown or banned purls.
//! **WORKED EXAMPLE:** Gate fails closed on banned package.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / AUTHORIZED LAB ONLY — supply-chain policy sketches.


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SbomVerdict {
    Allow,
    Deny,
}

pub fn sbom_gate(purls: &[String], banned: &[&str]) -> SbomVerdict {
    if purls.is_empty() {
        return SbomVerdict::Deny; // fail closed: no SBOM
    }
    for p in purls {
        if banned.iter().any(|b| p.contains(b)) {
            return SbomVerdict::Deny;
        }
    }
    SbomVerdict::Allow
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_sbom_denies() {
        assert_eq!(sbom_gate(&[], &[]), SbomVerdict::Deny);
    }

    #[test]
    fn banned_denies() {
        let purls = vec!["pkg:cargo/serde@1.0.0".into(), "pkg:npm/evil@9".into()];
        assert_eq!(sbom_gate(&purls, &["evil"]), SbomVerdict::Deny);
        assert_eq!(sbom_gate(&purls[..1], &["evil"]), SbomVerdict::Allow);
    }
}

