//! Lab 12-02 — Attribution required gate
//!
//! **WHY:** Merge/release of AI-assisted commits must require valid attribution.
//! **WORKED EXAMPLE:** Fail-closed merge gate when ai_assisted without valid record.
//! **HARD MODE:** Wipe; rebuild MergeDecision + attribution_required_gate.
//! DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.

use crate::lab_12_01_ai_commit_attribution::{validate_attribution, AttributionRecord};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MergeDecision {
    Accept,
    Block,
}

pub fn attribution_required_gate(r: &AttributionRecord) -> MergeDecision {
    if validate_attribution(r).is_err() {
        return MergeDecision::Block;
    }
    MergeDecision::Accept
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_incomplete_assisted() {
        let r = AttributionRecord {
            human_author: "dev".into(),
            ai_tool_id: "copilot".into(),
            prompt_hash: "".into(),
            ai_assisted: true,
        };
        assert_eq!(attribution_required_gate(&r), MergeDecision::Block);
    }

    #[test]
    fn accepts_complete() {
        let r = AttributionRecord {
            human_author: "dev".into(),
            ai_tool_id: "copilot".into(),
            prompt_hash: "abc".into(),
            ai_assisted: true,
        };
        assert_eq!(attribution_required_gate(&r), MergeDecision::Accept);
    }
}
