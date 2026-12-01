//! Lab 08-01 — Doc ACL model
//!
//! **WHY:** RAG without document ACLs exfiltrates restricted IP via retrieve.
//! **WORKED EXAMPLE:** DocAcl with readers list; principal may_read.
//! **HARD MODE:** Wipe; rebuild DocAcl + may_read.
//! DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocAcl {
    pub doc_id: String,
    pub readers: Vec<String>,
}

pub fn may_read(acl: &DocAcl, principal: &str) -> bool {
    if principal.is_empty() {
        return false;
    }
    acl.readers.iter().any(|r| r == principal)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reader_allowed() {
        let a = DocAcl {
            doc_id: "d1".into(),
            readers: vec!["alice".into(), "bob".into()],
        };
        assert!(may_read(&a, "alice"));
        assert!(!may_read(&a, "eve"));
        assert!(!may_read(&a, ""));
    }
}
