//! Lab 10-01 — Route by level/service
//!
//! **WHY:** Errors and audit services often need different sinks.
//! **WORKED EXAMPLE:** Rules map level/service → sink id.
//! **HARD MODE:** Wipe; rebuild route.
//! **FIDELITY:** Rule-based router sketch — not a vendor shipper.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub level: Option<String>,
    pub service: Option<String>,
    pub sink: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub level: String,
    pub service: String,
}

pub fn route(rules: &[Rule], default_sink: &str, r: &Record) -> String {
    for rule in rules {
        let level_ok = rule.level.as_ref().map(|l| l == &r.level).unwrap_or(true);
        let svc_ok = rule.service.as_ref().map(|s| s == &r.service).unwrap_or(true);
        if level_ok && svc_ok {
            return rule.sink.clone();
        }
    }
    default_sink.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routes_error_to_pager() {
        let rules = vec![
            Rule {
                level: Some("error".into()),
                service: None,
                sink: "pager".into(),
            },
            Rule {
                level: None,
                service: Some("audit".into()),
                sink: "audit-sink".into(),
            },
        ];
        let r = Record {
            level: "error".into(),
            service: "api".into(),
        };
        assert_eq!(route(&rules, "stdout", &r), "pager");
    }

    #[test]
    fn falls_through_to_default() {
        let r = Record {
            level: "info".into(),
            service: "api".into(),
        };
        assert_eq!(route(&[], "stdout", &r), "stdout");
    }
}
