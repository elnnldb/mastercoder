//! Lab 12-02 — PII minimization flags
//!
//! **WHY:** Store only fields required for the assurance level; flag the rest as redacted.
//! **WORKED EXAMPLE:** FieldPolicy marks retain vs redact.
//! **HARD MODE:** Wipe; rebuild apply_minimization.
//! DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldAction {
    Retain,
    Redact,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldPolicy {
    pub name: String,
    pub action: FieldAction,
}

pub fn apply_minimization(value: &str, action: FieldAction) -> String {
    match action {
        FieldAction::Retain => value.to_string(),
        FieldAction::Redact => "***".into(),
    }
}

pub fn minimized_record(fields: &[(String, String)], policy: &[FieldPolicy]) -> Vec<(String, String)> {
    fields
        .iter()
        .map(|(k, v)| {
            let action = policy
                .iter()
                .find(|p| &p.name == k)
                .map(|p| p.action)
                .unwrap_or(FieldAction::Redact); // fail-closed: unknown → redact
            (k.clone(), apply_minimization(v, action))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retains_only_allowed() {
        let fields = vec![
            ("full_name".into(), "Ada".into()),
            ("ssn".into(), "000-00-0000".into()),
        ];
        let policy = vec![FieldPolicy {
            name: "full_name".into(),
            action: FieldAction::Retain,
        }];
        let out = minimized_record(&fields, &policy);
        assert_eq!(out[0].1, "Ada");
        assert_eq!(out[1].1, "***");
    }
}
