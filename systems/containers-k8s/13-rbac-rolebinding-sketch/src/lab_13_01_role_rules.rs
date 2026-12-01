//! Lab 13-01 — Role rules
//!
//! **WHY:** Authorization is verb × resource against Role.rules.
//! **WORKED EXAMPLE:** rule_allows helper with wildcard "*".
//! **HARD MODE:** Wipe; rebuild RBAC rule match.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolicyRule {
    pub resources: Vec<String>,
    pub verbs: Vec<String>,
}

pub fn rule_allows(rule: &PolicyRule, verb: &str, resource: &str) -> bool {
    let verb_ok = rule.verbs.iter().any(|v| v == "*" || v == verb);
    let res_ok = rule.resources.iter().any(|r| r == "*" || r == resource);
    verb_ok && res_ok
}

pub fn role_allows(rules: &[PolicyRule], verb: &str, resource: &str) -> bool {
    rules.iter().any(|r| rule_allows(r, verb, resource))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_verb_and_resource() {
        let rules = vec![PolicyRule {
            resources: vec!["pods".into()],
            verbs: vec!["get".into(), "list".into()],
        }];
        assert!(role_allows(&rules, "get", "pods"));
        assert!(!role_allows(&rules, "delete", "pods"));
        assert!(!role_allows(&rules, "get", "secrets"));
    }

    #[test]
    fn wildcard() {
        let rules = vec![PolicyRule {
            resources: vec!["*".into()],
            verbs: vec!["*".into()],
        }];
        assert!(role_allows(&rules, "create", "deployments"));
    }
}
