//! Lab 01-02 — Abuse cases as structured data
//!
//! **WHY:** Abuse cases become regression inputs when they are data, not slides.
//! **WORKED EXAMPLE:** Serialize misuse preconditions + expected deny outcome.
//! **HARD MODE:** Rebuild AbuseCaseRecord parser from fixtures.
//! DEFENSIVE ONLY.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AbuseCaseRecord {
    pub id: &'static str,
    pub related_story: &'static str,
    pub precondition: &'static str,
    pub action: &'static str,
    pub expected: &'static str,
}

pub fn records() -> Vec<AbuseCaseRecord> {
    vec![
        AbuseCaseRecord {
            id: "ABUSE-01",
            related_story: "SEC-LOGIN-LOCKOUT",
            precondition: "attacker_has_email_list",
            action: "spray_passwords",
            expected: "lockout_or_throttle",
        },
        AbuseCaseRecord {
            id: "ABUSE-02",
            related_story: "SEC-EXPORT-AUTHZ",
            precondition: "valid_session_other_tenant",
            action: "export?tenant_id=foreign",
            expected: "403",
        },
        AbuseCaseRecord {
            id: "ABUSE-03",
            related_story: "SEC-SESSION-TIMEOUT",
            precondition: "stolen_cookie_after_idle",
            action: "replay_session",
            expected: "401",
        },
    ]
}

pub fn by_story(story: &str) -> Vec<AbuseCaseRecord> {
    records()
        .into_iter()
        .filter(|r| r.related_story == story)
        .collect()
}

pub fn expects_deny(r: &AbuseCaseRecord) -> bool {
    matches!(r.expected, "403" | "401" | "lockout_or_throttle")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn export_abuse_is_403() {
        let xs = by_story("SEC-EXPORT-AUTHZ");
        assert_eq!(xs.len(), 1);
        assert_eq!(xs[0].expected, "403");
        assert!(expects_deny(&xs[0]));
    }

    #[test]
    fn all_records_deny() {
        assert!(records().iter().all(expects_deny));
    }
}
