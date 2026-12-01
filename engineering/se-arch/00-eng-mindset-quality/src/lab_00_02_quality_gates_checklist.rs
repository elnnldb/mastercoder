//! Lab 00-02 — Quality gates checklist
//!
//! **WHY:** Gates fail closed. Rank severity so CI can block merge correctly.
//! **WORKED EXAMPLE:** lint/tests/security as blocking; style hint as advisory.
//! **HARD MODE:** blank and rebuild.

use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Blocking,
    Advisory,
}

pub fn gates() -> BTreeMap<&'static str, Severity> {
    BTreeMap::from([
        ("unit_tests", Severity::Blocking),
        ("lint", Severity::Blocking),
        ("security_scan", Severity::Blocking),
        ("style_hint", Severity::Advisory),
    ])
}

pub fn should_block(failed: &[&str]) -> bool {
    let g = gates();
    failed.iter().any(|f| g.get(f).copied().unwrap_or(Severity::Blocking) == Severity::Blocking)
}

pub fn gate_report(failed: &[&str]) -> (Vec<String>, Vec<String>) {
    let g = gates();
    let mut blocking = Vec::new();
    let mut advisory = Vec::new();
    let mut sorted: Vec<_> = failed.to_vec();
    sorted.sort();
    for f in sorted {
        match g.get(f).copied().unwrap_or(Severity::Blocking) {
            Severity::Blocking => blocking.push(f.to_string()),
            Severity::Advisory => advisory.push(f.to_string()),
        }
    }
    (blocking, advisory)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn advisory_alone_does_not_block() {
        assert!(!should_block(&["style_hint"]));
        let (_, advisory) = gate_report(&["style_hint"]);
        assert_eq!(advisory, vec!["style_hint".to_string()]);
    }

    #[test]
    fn lint_blocks() {
        assert!(should_block(&["lint", "style_hint"]));
        let (blocking, _) = gate_report(&["lint"]);
        assert!(blocking.contains(&"lint".to_string()));
    }
}
