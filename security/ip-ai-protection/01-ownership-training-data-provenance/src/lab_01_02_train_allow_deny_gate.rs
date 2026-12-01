//! Lab 01-02 — Allow/deny train gate
//!
//! **WHY:** License flags must drive a fail-closed train decision.
//! **WORKED EXAMPLE:** Deny if any dataset disallows training or record invalid.
//! **HARD MODE:** Wipe; rebuild TrainDecision + train_gate.
//! DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.

use crate::lab_01_01_dataset_license_record::{validate_record, DatasetRecord};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrainDecision {
    AllowTrain,
    DenyTrain,
}

pub fn train_gate(datasets: &[DatasetRecord]) -> TrainDecision {
    if datasets.is_empty() {
        return TrainDecision::DenyTrain;
    }
    for d in datasets {
        if validate_record(d).is_err() || !d.allows_training {
            return TrainDecision::DenyTrain;
        }
    }
    TrainDecision::AllowTrain
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(name: &str, allow: bool) -> DatasetRecord {
        DatasetRecord {
            name: name.into(),
            spdx_license_id: "MIT".into(),
            source_uri: "https://example.test".into(),
            allows_training: allow,
        }
    }

    #[test]
    fn empty_or_deny_flag_blocks() {
        assert_eq!(train_gate(&[]), TrainDecision::DenyTrain);
        assert_eq!(train_gate(&[ok("a", false)]), TrainDecision::DenyTrain);
    }

    #[test]
    fn all_allow_passes() {
        assert_eq!(
            train_gate(&[ok("a", true), ok("b", true)]),
            TrainDecision::AllowTrain
        );
    }
}
