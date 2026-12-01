//! Lab 04-01 — Permitted subtree
//!
//! **WHY:** CAs can restrict which DNS names subordinates may issue.
//! **WORKED EXAMPLE:** Name must end with a permitted DNS suffix.
//! **HARD MODE:** Wipe; rebuild permitted_ok alone.
//! DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NcError {
    NotPermitted,
}

pub fn permitted_ok(name: &str, permitted_suffixes: &[&str]) -> Result<(), NcError> {
    let n = name.to_ascii_lowercase();
    if permitted_suffixes
        .iter()
        .any(|s| n == s.to_ascii_lowercase() || n.ends_with(&format!(".{}", s.to_ascii_lowercase())))
    {
        Ok(())
    } else {
        Err(NcError::NotPermitted)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_subdomain() {
        assert!(permitted_ok("a.example.com", &["example.com"]).is_ok());
        assert!(permitted_ok("example.com", &["example.com"]).is_ok());
    }

    #[test]
    fn rejects_outside() {
        assert_eq!(
            permitted_ok("evil.com", &["example.com"]),
            Err(NcError::NotPermitted)
        );
    }
}
