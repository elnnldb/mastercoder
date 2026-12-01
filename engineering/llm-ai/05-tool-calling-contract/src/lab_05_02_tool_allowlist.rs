//! Lab 05-02 — Tool allowlist (defense)
//!
//! **WHY:** Prompt injection may request dangerous tools — allowlist before run.
//! **WORKED EXAMPLE:** Fail-closed allowlist gate.
//! **HARD MODE:** Wipe; rebuild is_allowed.
//! **SAFETY:** Defense only — not how to bypass tool gates.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Allowlist {
    pub names: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gate {
    Allow,
    Deny,
}

pub fn is_allowed(list: &Allowlist, tool_name: &str) -> Gate {
    if list.names.iter().any(|n| n == tool_name) {
        Gate::Allow
    } else {
        Gate::Deny
    }
}

pub fn default_deny_empty(list: &Allowlist) -> bool {
    list.names.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allowlisted() {
        let list = Allowlist {
            names: vec!["search".into(), "calc".into()],
        };
        assert_eq!(is_allowed(&list, "search"), Gate::Allow);
        assert_eq!(is_allowed(&list, "shell"), Gate::Deny);
    }

    #[test]
    fn empty_denies_all() {
        let list = Allowlist { names: vec![] };
        assert!(default_deny_empty(&list));
        assert_eq!(is_allowed(&list, "search"), Gate::Deny);
    }
}
