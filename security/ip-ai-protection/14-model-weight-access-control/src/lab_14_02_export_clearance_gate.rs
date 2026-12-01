//! Lab 14-02 — Export deny without clearance
//!
//! **WHY:** Role alone is insufficient — need explicit clearance ticket.
//! **WORKED EXAMPLE:** Fail-closed export_gate(role, clearance_present).
//! **HARD MODE:** Wipe; rebuild ExportDecision + export_gate.
//! DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.

use crate::lab_14_01_export_permission::{can_export_weights, Role};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportDecision {
    AllowExport,
    Deny,
}

pub fn export_gate(role: Role, clearance_present: bool) -> ExportDecision {
    if can_export_weights(role) && clearance_present {
        ExportDecision::AllowExport
    } else {
        ExportDecision::Deny
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requires_clearance() {
        assert_eq!(
            export_gate(Role::MlOps, false),
            ExportDecision::Deny
        );
        assert_eq!(
            export_gate(Role::MlOps, true),
            ExportDecision::AllowExport
        );
        assert_eq!(
            export_gate(Role::Engineer, true),
            ExportDecision::Deny
        );
    }
}
