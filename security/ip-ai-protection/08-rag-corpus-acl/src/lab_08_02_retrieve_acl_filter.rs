//! Lab 08-02 — Retrieve filter by ACL
//!
//! **WHY:** Candidates must be filtered by ACL before context assembly.
//! **WORKED EXAMPLE:** Fail-closed filter_docs retaining only may_read.
//! **HARD MODE:** Wipe; rebuild filter_docs.
//! DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.

use crate::lab_08_01_doc_acl_model::{may_read, DocAcl};

pub fn filter_docs<'a>(docs: &'a [DocAcl], principal: &str) -> Vec<&'a DocAcl> {
    docs.iter().filter(|d| may_read(d, principal)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_closed() {
        let docs = vec![
            DocAcl {
                doc_id: "public".into(),
                readers: vec!["alice".into(), "bob".into()],
            },
            DocAcl {
                doc_id: "secret".into(),
                readers: vec!["bob".into()],
            },
        ];
        let got: Vec<_> = filter_docs(&docs, "alice")
            .iter()
            .map(|d| d.doc_id.as_str())
            .collect();
        assert_eq!(got, vec!["public"]);
        assert!(filter_docs(&docs, "eve").is_empty());
    }
}
