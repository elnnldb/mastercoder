//! Lab 13-01 — Gate aggregator
//!
//! **WHY:** CI security pipeline merges SAST/secrets/SBOM/headers into one verdict.
//! **WORKED EXAMPLE:** Any failed child gate → aggregate fail.
//! **HARD MODE:** Rebuild aggregate from GateResult list.
//! DEFENSIVE ONLY — SDLC verify/release gates.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateResult {
    pub name: &'static str,
    pub passed: bool,
    pub highest: Severity,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    None,
    Low,
    Medium,
    High,
    Critical,
}

pub fn aggregate(gates: &[GateResult]) -> (bool, Severity) {
    let passed = gates.iter().all(|g| g.passed);
    let highest = gates
        .iter()
        .map(|g| g.highest)
        .max()
        .unwrap_or(Severity::None);
    (passed, highest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_green() {
        let gates = [
            GateResult {
                name: "sast",
                passed: true,
                highest: Severity::Low,
            },
            GateResult {
                name: "secrets",
                passed: true,
                highest: Severity::None,
            },
        ];
        let (ok, sev) = aggregate(&gates);
        assert!(ok);
        assert_eq!(sev, Severity::Low);
    }

    #[test]
    fn one_fail() {
        let gates = [
            GateResult {
                name: "sbom",
                passed: false,
                highest: Severity::High,
            },
            GateResult {
                name: "headers",
                passed: true,
                highest: Severity::None,
            },
        ];
        let (ok, sev) = aggregate(&gates);
        assert!(!ok);
        assert_eq!(sev, Severity::High);
    }
}
