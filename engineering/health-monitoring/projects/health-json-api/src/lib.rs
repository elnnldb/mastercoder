//! Health JSON API sketch — aggregate checks; never omit failures.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailPolicy {
    FailAny,
    FailCriticalOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckStatus {
    Up,
    Down,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DepCheck {
    pub name: String,
    pub ok: bool,
    pub critical: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Overall {
    Up,
    Degraded,
    Down,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HealthPayload {
    pub status: Overall,
    pub checks: Vec<(String, CheckStatus)>,
}

pub fn build_payload(deps: &[DepCheck], policy: FailPolicy) -> HealthPayload {
    let checks: Vec<(String, CheckStatus)> = deps
        .iter()
        .map(|d| {
            (
                d.name.clone(),
                if d.ok {
                    CheckStatus::Up
                } else {
                    CheckStatus::Down
                },
            )
        })
        .collect();

    let crit_fail = deps.iter().any(|d| !d.ok && d.critical);
    let any_fail = deps.iter().any(|d| !d.ok);
    let opt_fail = deps.iter().any(|d| !d.ok && !d.critical);

    let status = match policy {
        FailPolicy::FailAny => {
            if any_fail {
                Overall::Down
            } else {
                Overall::Up
            }
        }
        FailPolicy::FailCriticalOnly => {
            if crit_fail {
                Overall::Down
            } else if opt_fail {
                Overall::Degraded
            } else {
                Overall::Up
            }
        }
    };

    HealthPayload { status, checks }
}

pub fn render_jsonish(p: &HealthPayload) -> String {
    let mut s = format!("{{\"status\":\"{:?}\",\"checks\":[", p.status);
    for (i, (name, st)) in p.checks.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s.push_str(&format!("{{\"name\":\"{name}\",\"status\":\"{st:?}\"}}"));
    }
    s.push_str("]}");
    s
}

pub fn omits_failed(p: &HealthPayload, deps: &[DepCheck]) -> bool {
    deps.iter()
        .filter(|d| !d.ok)
        .any(|d| !p.checks.iter().any(|(n, st)| n == &d.name && *st == CheckStatus::Down))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn critical_policy_degrades() {
        let deps = vec![
            DepCheck {
                name: "db".into(),
                ok: true,
                critical: true,
            },
            DepCheck {
                name: "cache".into(),
                ok: false,
                critical: false,
            },
        ];
        let p = build_payload(&deps, FailPolicy::FailCriticalOnly);
        assert_eq!(p.status, Overall::Degraded);
        assert!(!omits_failed(&p, &deps));
        let text = render_jsonish(&p);
        assert!(text.contains("cache"));
        assert!(text.contains("Down"));
    }

    #[test]
    fn fail_any_downs() {
        let deps = vec![DepCheck {
            name: "q".into(),
            ok: false,
            critical: false,
        }];
        let p = build_payload(&deps, FailPolicy::FailAny);
        assert_eq!(p.status, Overall::Down);
        assert_eq!(p.checks.len(), 1);
    }
}
