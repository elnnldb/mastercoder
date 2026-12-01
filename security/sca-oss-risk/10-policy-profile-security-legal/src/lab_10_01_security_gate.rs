//! Lab 10-01 — Security gate
//!
//! **WHY:** Security profiles block release on CRITICAL findings.
//! **WORKED EXAMPLE:** Any Critical → Deny; empty findings → Allow.
//! **HARD MODE:** Wipe; rebuild Gate + security_gate.
//! DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sev {
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gate {
    Allow,
    Deny,
}

pub fn security_gate(findings: &[Sev]) -> Gate {
    if findings.iter().any(|s| *s == Sev::Critical) {
        Gate::Deny
    } else {
        Gate::Allow
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn critical_denies() {
        assert_eq!(security_gate(&[Sev::Low, Sev::Critical]), Gate::Deny);
        assert_eq!(security_gate(&[Sev::High]), Gate::Allow);
        assert_eq!(security_gate(&[]), Gate::Allow);
    }
}
