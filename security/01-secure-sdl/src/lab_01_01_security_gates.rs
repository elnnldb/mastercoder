//! Lab 01-01 — Security gate checklist
//!
//! **WHY:** SDL gates stop insecure changes before merge/release.
//! **WORKED EXAMPLE:** Missing threat model → gate fails.
//! **HARD MODE:** Rebuild gate evaluator from policies.
//! DEFENSIVE ONLY.

#[derive(Debug, Default, Clone)]
pub struct ChangeSet {
    pub has_threat_model: bool,
    pub has_dependency_scan: bool,
    pub has_secret_scan: bool,
    pub has_security_tests: bool,
}

pub fn missing_gates(cs: &ChangeSet) -> Vec<&'static str> {
    let mut missing = Vec::new();
    if !cs.has_threat_model { missing.push("threat_model"); }
    if !cs.has_dependency_scan { missing.push("dependency_scan"); }
    if !cs.has_secret_scan { missing.push("secret_scan"); }
    if !cs.has_security_tests { missing.push("security_tests"); }
    missing
}

pub fn gate_pass(cs: &ChangeSet) -> bool {
    missing_gates(cs).is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_gates_pass() {
        let cs = ChangeSet {
            has_threat_model: true,
            has_dependency_scan: true,
            has_secret_scan: true,
            has_security_tests: true,
        };
        assert!(gate_pass(&cs));
        assert!(missing_gates(&cs).is_empty());
    }

    #[test]
    fn missing_secret_scan() {
        let cs = ChangeSet {
            has_threat_model: true,
            has_dependency_scan: true,
            has_secret_scan: false,
            has_security_tests: true,
        };
        assert!(!gate_pass(&cs));
        assert!(missing_gates(&cs).contains(&"secret_scan"));
    }
}
