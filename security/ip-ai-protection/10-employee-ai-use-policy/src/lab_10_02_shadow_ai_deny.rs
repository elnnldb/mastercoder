//! Lab 10-02 — Shadow-AI deny
//!
//! **WHY:** Unapproved consumer AI tools are a primary IP-leak channel.
//! **WORKED EXAMPLE:** Deny when tool not in approved catalog (fail-closed).
//! **HARD MODE:** Wipe; rebuild UseDecision + shadow_ai_gate.
//! DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.

use crate::lab_10_01_approved_tools_catalog::{catalog_status, ToolStatus};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UseDecision {
    Allow,
    DenyShadow,
}

pub fn shadow_ai_gate(tool_id: &str, approved: &[&str]) -> UseDecision {
    match catalog_status(tool_id, approved) {
        ToolStatus::Approved => UseDecision::Allow,
        ToolStatus::Unknown => UseDecision::DenyShadow,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn denies_shadow() {
        let a = ["corp-copilot"];
        assert_eq!(shadow_ai_gate("corp-copilot", &a), UseDecision::Allow);
        assert_eq!(shadow_ai_gate("chatgpt-web", &a), UseDecision::DenyShadow);
    }
}
