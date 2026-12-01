//! Lab 05-02 — No silent omit of failed check
//!
//! **WHY:** Omitting failed checks lies to operators and automations.
//! **WORKED EXAMPLE:** serialize_checks keeps Down entries.
//! **HARD MODE:** Wipe; rebuild include_failed rule.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckStatus {
    Up,
    Down,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Check {
    pub name: String,
    pub status: CheckStatus,
}

/// Failed checks MUST appear — never filter them out.
pub fn visible_checks(checks: &[Check]) -> Vec<&Check> {
    checks.iter().collect()
}

pub fn failed_names(checks: &[Check]) -> Vec<&str> {
    checks
        .iter()
        .filter(|c| c.status == CheckStatus::Down)
        .map(|c| c.name.as_str())
        .collect()
}

pub fn silently_omits_failures(checks: &[Check], visible: &[&Check]) -> bool {
    let failed: Vec<&str> = failed_names(checks);
    failed.iter().any(|n| !visible.iter().any(|c| c.name == *n))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_check_present() {
        let checks = vec![
            Check {
                name: "db".into(),
                status: CheckStatus::Down,
            },
            Check {
                name: "api".into(),
                status: CheckStatus::Up,
            },
        ];
        let vis = visible_checks(&checks);
        assert!(!silently_omits_failures(&checks, &vis));
        assert_eq!(failed_names(&checks), vec!["db"]);
        assert_eq!(vis.len(), 2);
    }
}
