//! Lab 14-01 — Retest checklist
//!
//! **WHY:** Retests verify remediations with explicit pass/fail criteria — not re-hacking.
//! **WORKED EXAMPLE:** checklist items bound to finding ids.
//! **HARD MODE:** Wipe; rebuild checklist item model.
//! AUTHORIZED ASSESSMENT ONLY — You only assess systems you own or have written authorization for.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RetestItem {
    pub finding_id: String,
    pub criterion: String,
    pub evidence_needed: String,
}

pub fn sample_checklist() -> Vec<RetestItem> {
    vec![
        RetestItem {
            finding_id: "F-001".into(),
            criterion: "CSP header present on HTML responses".into(),
            evidence_needed: "fixture response showing Content-Security-Policy".into(),
        },
        RetestItem {
            finding_id: "F-002".into(),
            criterion: "role change endpoint denies user role in policy matrix".into(),
            evidence_needed: "updated policy matrix + unit test".into(),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_items() {
        let c = sample_checklist();
        assert_eq!(c.len(), 2);
        assert!(c.iter().all(|i| !i.criterion.is_empty()));
    }
}
