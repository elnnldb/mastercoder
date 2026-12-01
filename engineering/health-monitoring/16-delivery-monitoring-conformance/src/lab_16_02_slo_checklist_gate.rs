//! Lab 16-02 — SLO checklist gate
//!
//! **WHY:** Ship blocked until SLO + error budget + alert routing exist.
//! **WORKED EXAMPLE:** ConformanceGate ANDs checklists.
//! **HARD MODE:** Wipe; rebuild gate.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SloChecklist {
    pub has_sli: bool,
    pub has_slo_target: bool,
    pub has_error_budget: bool,
    pub has_alert_routing: bool,
}

impl SloChecklist {
    pub fn all_pass(&self) -> bool {
        self.has_sli && self.has_slo_target && self.has_error_budget && self.has_alert_routing
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gate {
    Allow,
    Block,
}

pub fn conformance_gate(probes_metrics_ok: bool, slo: &SloChecklist) -> Gate {
    if probes_metrics_ok && slo.all_pass() {
        Gate::Allow
    } else {
        Gate::Block
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_without_slo() {
        let slo = SloChecklist::default();
        assert_eq!(conformance_gate(true, &slo), Gate::Block);
    }

    #[test]
    fn allows_full_conformance() {
        let slo = SloChecklist {
            has_sli: true,
            has_slo_target: true,
            has_error_budget: true,
            has_alert_routing: true,
        };
        assert_eq!(conformance_gate(true, &slo), Gate::Allow);
    }
}
