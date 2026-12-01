//! Lab 04-02 — Excluded subtree
//!
//! **WHY:** Exclusion overrides even if otherwise permitted.
//! **WORKED EXAMPLE:** Fail if name matches an excluded suffix.
//! **HARD MODE:** Wipe; rebuild excluded_blocks alone.
//! DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NcError {
    Excluded,
}

pub fn matches_suffix(name: &str, suffix: &str) -> bool {
    let n = name.to_ascii_lowercase();
    let s = suffix.to_ascii_lowercase();
    n == s || n.ends_with(&format!(".{s}"))
}

pub fn excluded_blocks(name: &str, excluded: &[&str]) -> Result<(), NcError> {
    if excluded.iter().any(|s| matches_suffix(name, s)) {
        Err(NcError::Excluded)
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_excluded() {
        assert_eq!(
            excluded_blocks("bad.internal.example.com", &["internal.example.com"]),
            Err(NcError::Excluded)
        );
    }

    #[test]
    fn allows_non_excluded() {
        assert!(excluded_blocks("api.example.com", &["internal.example.com"]).is_ok());
    }
}
