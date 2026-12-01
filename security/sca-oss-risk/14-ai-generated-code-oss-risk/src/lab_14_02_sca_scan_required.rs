//! Lab 14-02 — SCA scan required
//!
//! **WHY:** AI-assisted files must not merge without an SCA pass.
//! **WORKED EXAMPLE:** ai_assisted ∧ !sca_done → RequireScan / BlockMerge.
//! **HARD MODE:** Wipe; rebuild MergeDecision + merge_gate.
//! DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MergeDecision {
    Allow,
    RequireScan,
    BlockMerge,
}

pub fn merge_gate(ai_assisted: bool, sca_done: bool, sca_clean: bool) -> MergeDecision {
    if ai_assisted && !sca_done {
        return MergeDecision::RequireScan;
    }
    if ai_assisted && sca_done && !sca_clean {
        return MergeDecision::BlockMerge;
    }
    MergeDecision::Allow
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requires_scan_then_blocks_dirty() {
        assert_eq!(merge_gate(true, false, false), MergeDecision::RequireScan);
        assert_eq!(merge_gate(true, true, false), MergeDecision::BlockMerge);
        assert_eq!(merge_gate(true, true, true), MergeDecision::Allow);
        assert_eq!(merge_gate(false, false, false), MergeDecision::Allow);
    }
}
