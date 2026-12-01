//! Lab 15-02 — Conformance gate pass/fail
//!
//! **WHY:** Ship only when coverage + defensive invariants hold.
//! **WORKED EXAMPLE:** Gate requires full checklist + caps enabled.
//! **HARD MODE:** Wipe; rebuild gate predicate.
//! DEFENSIVE — delivery bar.

use crate::lab_15_01_rfc_coverage_checklist::{coverage_ratio, track_checklist};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GateInputs {
    pub caps_enabled: bool,
    pub goldens_green: bool,
    pub no_amp_pocs: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gate {
    Pass,
    Fail,
}

pub fn conformance_gate(i: GateInputs) -> Gate {
    let ratio = coverage_ratio(&track_checklist());
    if ratio >= 1.0 && i.caps_enabled && i.goldens_green && i.no_amp_pocs {
        Gate::Pass
    } else {
        Gate::Fail
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passes_when_ready() {
        assert_eq!(
            conformance_gate(GateInputs {
                caps_enabled: true,
                goldens_green: true,
                no_amp_pocs: true,
            }),
            Gate::Pass
        );
    }

    #[test]
    fn fails_without_caps() {
        assert_eq!(
            conformance_gate(GateInputs {
                caps_enabled: false,
                goldens_green: true,
                no_amp_pocs: true,
            }),
            Gate::Fail
        );
    }

    #[test]
    fn fails_if_amp_present() {
        assert_eq!(
            conformance_gate(GateInputs {
                caps_enabled: true,
                goldens_green: true,
                no_amp_pocs: false,
            }),
            Gate::Fail
        );
    }
}
