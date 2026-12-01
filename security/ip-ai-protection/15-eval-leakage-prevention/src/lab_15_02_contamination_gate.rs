//! Lab 15-02 — Contamination gate
//!
//! **WHY:** Training batches that intersect the test set must be blocked.
//! **WORKED EXAMPLE:** Any membership hit → Contaminated / Block.
//! **HARD MODE:** Wipe; rebuild Contamination + contamination_gate.
//! DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.
//! FIDELITY: batch membership sketch only.

use crate::lab_15_01_testset_membership::in_testset;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Contamination {
    Clean,
    Contaminated,
}

pub fn contamination_gate(batch: &[&str], test_hashes: &[u64]) -> Contamination {
    if batch.iter().any(|i| in_testset(i, test_hashes)) {
        Contamination::Contaminated
    } else {
        Contamination::Clean
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_15_01_testset_membership::item_hash;

    #[test]
    fn detects_leak() {
        let t = [item_hash("eval-9")];
        assert_eq!(
            contamination_gate(&["train-a", "eval-9"], &t),
            Contamination::Contaminated
        );
        assert_eq!(
            contamination_gate(&["train-a", "train-b"], &t),
            Contamination::Clean
        );
    }
}
