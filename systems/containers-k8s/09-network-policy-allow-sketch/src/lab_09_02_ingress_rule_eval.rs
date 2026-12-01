//! Lab 09-02 — Ingress rule eval
//!
//! **WHY:** Traffic allowed only if an ingress rule matches from+port.
//! **WORKED EXAMPLE:** Evaluate allow/deny for a connection attempt.
//! **HARD MODE:** Wipe; rebuild evaluate_ingress.

use std::collections::BTreeMap;

pub type Labels = BTreeMap<String, String>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IngressRule {
    pub from_selector: Labels,
    pub ports: Vec<u16>, // empty ⇒ all ports
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Allow,
    Deny,
}

fn labels_match(selector: &Labels, labels: &Labels) -> bool {
    if selector.is_empty() {
        return true;
    }
    selector
        .iter()
        .all(|(k, v)| labels.get(k).map(|pv| pv == v).unwrap_or(false))
}

/// Default-deny: allow iff any rule matches source labels and port.
pub fn evaluate_ingress(
    rules: &[IngressRule],
    src_labels: &Labels,
    port: u16,
) -> Verdict {
    for r in rules {
        let port_ok = r.ports.is_empty() || r.ports.contains(&port);
        if port_ok && labels_match(&r.from_selector, src_labels) {
            return Verdict::Allow;
        }
    }
    Verdict::Deny
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels(pairs: &[(&str, &str)]) -> Labels {
        pairs.iter().map(|(k, v)| ((*k).into(), (*v).into())).collect()
    }

    #[test]
    fn allow_matching_from_and_port() {
        let rules = vec![IngressRule {
            from_selector: labels(&[("app", "web")]),
            ports: vec![5432],
        }];
        assert_eq!(
            evaluate_ingress(&rules, &labels(&[("app", "web")]), 5432),
            Verdict::Allow
        );
        assert_eq!(
            evaluate_ingress(&rules, &labels(&[("app", "web")]), 80),
            Verdict::Deny
        );
        assert_eq!(
            evaluate_ingress(&rules, &labels(&[("app", "batch")]), 5432),
            Verdict::Deny
        );
    }

    #[test]
    fn empty_ports_means_all() {
        let rules = vec![IngressRule {
            from_selector: labels(&[("app", "web")]),
            ports: vec![],
        }];
        assert_eq!(
            evaluate_ingress(&rules, &labels(&[("app", "web")]), 9),
            Verdict::Allow
        );
    }

    #[test]
    fn default_deny_no_rules() {
        assert_eq!(
            evaluate_ingress(&[], &labels(&[("app", "web")]), 80),
            Verdict::Deny
        );
    }
}
