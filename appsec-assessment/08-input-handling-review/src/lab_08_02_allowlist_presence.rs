//! Lab 08-02 — Allowlist presence check
//!
//! **WHY:** Privileged inputs should declare an allowlist — review presence, not bypass recipes.
//! **WORKED EXAMPLE:** enum/status fields require non-empty allowlist entries.
//! **HARD MODE:** Wipe; rebuild allowlist gate.
//! AUTHORIZED ASSESSMENT ONLY — You only assess systems you own or have written authorization for.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InputPolicy {
    pub field: String,
    pub allowlist: Vec<String>,
    pub requires_allowlist: bool,
}

pub fn allowlist_ok(p: &InputPolicy) -> bool {
    if !p.requires_allowlist {
        return true;
    }
    !p.allowlist.is_empty()
}

pub fn gaps(policies: &[InputPolicy]) -> Vec<&InputPolicy> {
    policies.iter().filter(|p| !allowlist_ok(p)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_with_allowlist() {
        let p = InputPolicy {
            field: "order_status".into(),
            allowlist: vec!["new".into(), "paid".into(), "shipped".into()],
            requires_allowlist: true,
        };
        assert!(allowlist_ok(&p));
    }

    #[test]
    fn missing_allowlist_gap() {
        let policies = vec![InputPolicy {
            field: "role".into(),
            allowlist: vec![],
            requires_allowlist: true,
        }];
        assert_eq!(gaps(&policies).len(), 1);
    }
}
