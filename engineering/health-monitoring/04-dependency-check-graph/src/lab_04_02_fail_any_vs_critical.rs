//! Lab 04-02 — Fail-any vs fail-critical
//!
//! **WHY:** Optional deps should degrade, not take the service fully down.
//! **WORKED EXAMPLE:** Aggregate with FailAny vs FailCriticalOnly.
//! **HARD MODE:** Wipe; rebuild aggregate_health.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailPolicy {
    FailAny,
    FailCriticalOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HealthStatus {
    Up,
    Degraded,
    Down,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DepResult {
    pub ok: bool,
    pub critical: bool,
}

pub fn aggregate_health(deps: &[DepResult], policy: FailPolicy) -> HealthStatus {
    let any_fail = deps.iter().any(|d| !d.ok);
    let crit_fail = deps.iter().any(|d| !d.ok && d.critical);
    let opt_fail = deps.iter().any(|d| !d.ok && !d.critical);
    match policy {
        FailPolicy::FailAny => {
            if any_fail {
                HealthStatus::Down
            } else {
                HealthStatus::Up
            }
        }
        FailPolicy::FailCriticalOnly => {
            if crit_fail {
                HealthStatus::Down
            } else if opt_fail {
                HealthStatus::Degraded
            } else {
                HealthStatus::Up
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fail_any_downs_on_optional() {
        let deps = [DepResult {
            ok: false,
            critical: false,
        }];
        assert_eq!(
            aggregate_health(&deps, FailPolicy::FailAny),
            HealthStatus::Down
        );
    }

    #[test]
    fn fail_critical_degrades_on_optional() {
        let deps = [
            DepResult {
                ok: true,
                critical: true,
            },
            DepResult {
                ok: false,
                critical: false,
            },
        ];
        assert_eq!(
            aggregate_health(&deps, FailPolicy::FailCriticalOnly),
            HealthStatus::Degraded
        );
    }

    #[test]
    fn critical_fail_downs() {
        let deps = [DepResult {
            ok: false,
            critical: true,
        }];
        assert_eq!(
            aggregate_health(&deps, FailPolicy::FailCriticalOnly),
            HealthStatus::Down
        );
    }
}
