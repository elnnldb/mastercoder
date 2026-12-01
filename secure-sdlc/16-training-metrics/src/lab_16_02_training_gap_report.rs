//! Lab 16-02 — Training gap report
//!
//! **WHY:** Uncovered controls become training backlog with owners/phases.
//! **WORKED EXAMPLE:** SBOM-GATE + IR-SLA appear in gap report.
//! **HARD MODE:** Rebuild report from coverage flags.
//! DEFENSIVE ONLY.

use crate::lab_16_01_control_coverage::{program_controls, Control};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gap {
    pub control_id: &'static str,
    pub phase: &'static str,
    pub training_module: &'static str,
}

fn training_for(id: &str) -> &'static str {
    match id {
        "SBOM-GATE" => "05-dependency-sbom-cve",
        "IR-SLA" => "15-incident-vuln-mgmt",
        "SAST" => "04-sast-patterns",
        "SECRETS-SCAN" => "06-secrets-scanning",
        "TM-STRIDE" => "02-threat-modeling-stride",
        "REQ-STORIES" => "01-security-requirements",
        _ => "00-appsec-mindset",
    }
}

pub fn gaps(controls: &[Control]) -> Vec<Gap> {
    controls
        .iter()
        .filter(|c| !c.covered)
        .map(|c| Gap {
            control_id: c.id,
            phase: c.phase,
            training_module: training_for(c.id),
        })
        .collect()
}

pub fn gap_report() -> Vec<Gap> {
    gaps(&program_controls())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_uncovered() {
        let g = gap_report();
        assert_eq!(g.len(), 2);
        assert!(g.iter().any(|x| x.control_id == "SBOM-GATE"));
        assert!(g.iter().any(|x| x.training_module == "15-incident-vuln-mgmt"));
    }
}
