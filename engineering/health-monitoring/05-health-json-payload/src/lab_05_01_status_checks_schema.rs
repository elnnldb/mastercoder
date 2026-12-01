//! Lab 05-01 — status + checks[] schema
//!
//! **WHY:** Callers need a stable health document shape.
//! **WORKED EXAMPLE:** HealthDocument with status and checks.
//! **HARD MODE:** Wipe; rebuild schema types + overall_status.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckStatus {
    Up,
    Down,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Check {
    pub name: String,
    pub status: CheckStatus,
    pub detail: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverallStatus {
    Up,
    Down,
    Degraded,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HealthDocument {
    pub status: OverallStatus,
    pub checks: Vec<Check>,
}

pub fn overall_from_checks(checks: &[Check]) -> OverallStatus {
    if checks.iter().all(|c| c.status == CheckStatus::Up) {
        OverallStatus::Up
    } else if checks.iter().all(|c| c.status == CheckStatus::Down) {
        OverallStatus::Down
    } else {
        OverallStatus::Degraded
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_up() {
        let checks = vec![Check {
            name: "self".into(),
            status: CheckStatus::Up,
            detail: None,
        }];
        assert_eq!(overall_from_checks(&checks), OverallStatus::Up);
    }

    #[test]
    fn mixed_is_degraded() {
        let checks = vec![
            Check {
                name: "db".into(),
                status: CheckStatus::Up,
                detail: None,
            },
            Check {
                name: "cache".into(),
                status: CheckStatus::Down,
                detail: Some("timeout".into()),
            },
        ];
        assert_eq!(overall_from_checks(&checks), OverallStatus::Degraded);
        let doc = HealthDocument {
            status: OverallStatus::Degraded,
            checks,
        };
        assert_eq!(doc.checks.len(), 2);
    }
}
