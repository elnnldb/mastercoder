//! Lab 01-01 — Security user stories
//!
//! **WHY:** Security requirements must be testable stories, not vague "be secure."
//! **WORKED EXAMPLE:** As a system, I must lock out after N failed logins.
//! **HARD MODE:** Write acceptance criteria from story ids alone.
//! DEFENSIVE ONLY — requirements phase of SDLC.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecurityStory {
    pub id: &'static str,
    pub as_a: &'static str,
    pub i_want: &'static str,
    pub so_that: &'static str,
    pub acceptance: Vec<&'static str>,
}

pub fn catalog() -> Vec<SecurityStory> {
    vec![
        SecurityStory {
            id: "SEC-LOGIN-LOCKOUT",
            as_a: "system",
            i_want: "lock accounts after 5 failed logins in 15m",
            so_that: "credential stuffing is rate-limited",
            acceptance: vec![
                "5 failures within 15m → locked",
                "lock duration >= 15m",
                "admin unlock audited",
            ],
        },
        SecurityStory {
            id: "SEC-SESSION-TIMEOUT",
            as_a: "security_officer",
            i_want: "idle sessions expire after 30m",
            so_that: "stolen cookies have limited life",
            acceptance: vec!["idle > 30m → 401", "absolute max session 12h"],
        },
        SecurityStory {
            id: "SEC-EXPORT-AUTHZ",
            as_a: "tenant_admin",
            i_want: "exports scoped to my tenant only",
            so_that: "cross-tenant disclosure is blocked",
            acceptance: vec!["foreign tenant_id → 403", "export audit row written"],
        },
    ]
}

pub fn find(id: &str) -> Option<SecurityStory> {
    catalog().into_iter().find(|s| s.id == id)
}

pub fn acceptance_count(id: &str) -> usize {
    find(id).map(|s| s.acceptance.len()).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lockout_story_exists() {
        let s = find("SEC-LOGIN-LOCKOUT").unwrap();
        assert!(s.acceptance.iter().any(|a| a.contains("5 failures")));
    }

    #[test]
    fn export_has_two_criteria() {
        assert_eq!(acceptance_count("SEC-EXPORT-AUTHZ"), 2);
    }
}
