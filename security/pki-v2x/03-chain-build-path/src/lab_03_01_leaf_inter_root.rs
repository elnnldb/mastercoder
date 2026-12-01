//! Lab 03-01 — Leaf → intermediate → root
//!
//! **WHY:** Trust is a chain of issuer links, not a single cert.
//! **WORKED EXAMPLE:** Verify each cert's issuer equals next subject's name; end at root.
//! **HARD MODE:** Wipe; rebuild ChainCert + build_path alone.
//! DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChainCert {
    pub subject: String,
    pub issuer: String,
    pub is_root: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChainError {
    BrokenLink,
    Empty,
    NoRoot,
}

/// `ordered` is leaf-first: [leaf, inter..., root]
pub fn build_path(ordered: &[ChainCert]) -> Result<Vec<String>, ChainError> {
    if ordered.is_empty() {
        return Err(ChainError::Empty);
    }
    for i in 0..ordered.len() - 1 {
        if ordered[i].issuer != ordered[i + 1].subject {
            return Err(ChainError::BrokenLink);
        }
    }
    if !ordered.last().unwrap().is_root {
        return Err(ChainError::NoRoot);
    }
    Ok(ordered.iter().map(|c| c.subject.clone()).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_three() {
        let chain = vec![
            ChainCert { subject: "CN=Leaf".into(), issuer: "CN=Inter".into(), is_root: false },
            ChainCert { subject: "CN=Inter".into(), issuer: "CN=Root".into(), is_root: false },
            ChainCert { subject: "CN=Root".into(), issuer: "CN=Root".into(), is_root: true },
        ];
        assert_eq!(
            build_path(&chain).unwrap(),
            vec!["CN=Leaf", "CN=Inter", "CN=Root"]
        );
    }

    #[test]
    fn broken_link() {
        let chain = vec![
            ChainCert { subject: "CN=Leaf".into(), issuer: "CN=Other".into(), is_root: false },
            ChainCert { subject: "CN=Root".into(), issuer: "CN=Root".into(), is_root: true },
        ];
        assert_eq!(build_path(&chain), Err(ChainError::BrokenLink));
    }
}
