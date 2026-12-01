//! Lab 06-02 — License + CVE gate
//!
//! **WHY:** Block release on forbidden licenses or known critical CVEs.
//! **WORKED EXAMPLE:** GPL-3.0 forbidden; CVE critical fails gate.
//! **HARD MODE:** Rebuild policy evaluator.
//! DEFENSIVE ONLY.

use std::collections::HashSet;

fn forbidden_licenses() -> HashSet<&'static str> {
    HashSet::from(["GPL-3.0", "AGPL-3.0"])
}

#[derive(Debug, Clone)]
pub struct Finding {
    pub component: String,
    pub license: String,
    pub cve_severity: Option<String>,
}

pub fn gate_failures(findings: &[Finding]) -> Vec<String> {
    let mut fails = Vec::new();
    for f in findings {
        if forbidden_licenses().contains(f.license.as_str()) {
            fails.push(format!("license:{}:{}", f.component, f.license));
        }
        if matches!(f.cve_severity.as_deref(), Some("high") | Some("critical")) {
            fails.push(format!(
                "cve:{}:{}",
                f.component,
                f.cve_severity.as_deref().unwrap()
            ));
        }
    }
    fails
}

pub fn may_release(findings: &[Finding]) -> bool {
    gate_failures(findings).is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ok() {
        assert!(may_release(&[Finding {
            component: "requests".into(),
            license: "Apache-2.0".into(),
            cve_severity: None,
        }]));
    }

    #[test]
    fn blocks() {
        let fs = [
            Finding {
                component: "old".into(),
                license: "MIT".into(),
                cve_severity: Some("critical".into()),
            },
            Finding {
                component: "x".into(),
                license: "GPL-3.0".into(),
                cve_severity: None,
            },
        ];
        let fails = gate_failures(&fs);
        assert!(fails.iter().any(|x| x.starts_with("cve:")));
        assert!(fails.iter().any(|x| x.starts_with("license:")));
        assert!(!may_release(&fs));
    }
}
