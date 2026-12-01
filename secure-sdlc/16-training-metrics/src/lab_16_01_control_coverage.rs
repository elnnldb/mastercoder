//! Lab 16-01 — Control coverage metrics
//!
//! **WHY:** Training/program metrics track which SDLC controls are covered.
//! **WORKED EXAMPLE:** covered/total → percentage.
//! **HARD MODE:** Rebuild coverage from control checklist.
//! DEFENSIVE ONLY — measure the program.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Control {
    pub id: &'static str,
    pub phase: &'static str,
    pub covered: bool,
}

pub fn program_controls() -> Vec<Control> {
    vec![
        Control {
            id: "REQ-STORIES",
            phase: "requirements",
            covered: true,
        },
        Control {
            id: "TM-STRIDE",
            phase: "design",
            covered: true,
        },
        Control {
            id: "SAST",
            phase: "verify",
            covered: true,
        },
        Control {
            id: "SECRETS-SCAN",
            phase: "verify",
            covered: true,
        },
        Control {
            id: "SBOM-GATE",
            phase: "release",
            covered: false,
        },
        Control {
            id: "IR-SLA",
            phase: "respond",
            covered: false,
        },
    ]
}

pub fn coverage(controls: &[Control]) -> f64 {
    if controls.is_empty() {
        return 0.0;
    }
    let covered = controls.iter().filter(|c| c.covered).count() as f64;
    covered / controls.len() as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_of_six() {
        let c = program_controls();
        let cov = coverage(&c);
        assert!((cov - 4.0 / 6.0).abs() < 1e-9);
    }

    #[test]
    fn empty_zero() {
        assert_eq!(coverage(&[]), 0.0);
    }
}
