//! Lab 08-02 — chain order mental model
//!
//! **WHY:** TLS presents leaf first, then intermediates. Trust anchors stay in the
//! store. This lab checks a simple name-chain without crypto validation.
//!
//! **WORKED EXAMPLE:** leaf→int→root names; detect wrong order.
//!
//! **HARD MODE:** blank and rebuild in 48h.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CertName {
    pub subject: String,
    pub issuer: String,
}

pub fn chain_ok(certs: &[CertName], trust_anchor_subject: &str) -> bool {
    if certs.is_empty() {
        return false;
    }
    for i in 0..certs.len() - 1 {
        if certs[i].issuer != certs[i + 1].subject {
            return false;
        }
    }
    let last = &certs[certs.len() - 1];
    last.issuer == trust_anchor_subject || last.subject == trust_anchor_subject
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leaf_int_root() {
        let chain = vec![
            CertName {
                subject: "leaf".into(),
                issuer: "int".into(),
            },
            CertName {
                subject: "int".into(),
                issuer: "root".into(),
            },
        ];
        assert!(chain_ok(&chain, "root"));
    }

    #[test]
    fn wrong_order_fails() {
        let chain = vec![
            CertName {
                subject: "int".into(),
                issuer: "root".into(),
            },
            CertName {
                subject: "leaf".into(),
                issuer: "int".into(),
            },
        ];
        assert!(!chain_ok(&chain, "root"));
    }
}
