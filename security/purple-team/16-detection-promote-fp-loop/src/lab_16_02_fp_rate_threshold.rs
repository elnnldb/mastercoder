//! Lab 16-02 — FP rate threshold blocks promote
//!
//! **WHY:** High false-positive rate must block promotion into prod.
//! **WORKED EXAMPLE:** fp_rate 0.08 vs max 0.05 → block; 0.02 → allow.
//! **HARD MODE:** Wipe; rebuild `fp_gate` / `maybe_promote`.
//! AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.

use crate::lab_16_01_promote_gate::{PromoteError, PromotePipeline};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FpStats {
    pub true_positives: u64,
    pub false_positives: u64,
}

impl FpStats {
    pub fn fp_rate(self) -> f64 {
        let denom = self.true_positives + self.false_positives;
        if denom == 0 {
            0.0
        } else {
            self.false_positives as f64 / denom as f64
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct FpGate {
    pub max_fp_rate: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum FpPromoteError {
    Pipeline(PromoteError),
    FpTooHigh { rate: f64, max: f64 },
}

impl FpGate {
    pub fn allows(self, stats: FpStats) -> bool {
        stats.fp_rate() <= self.max_fp_rate
    }

    pub fn maybe_promote(
        self,
        pipeline: &mut PromotePipeline,
        rule_id: &str,
        stats: FpStats,
    ) -> Result<(), FpPromoteError> {
        let rate = stats.fp_rate();
        if rate > self.max_fp_rate {
            return Err(FpPromoteError::FpTooHigh {
                rate,
                max: self.max_fp_rate,
            });
        }
        pipeline
            .promote(rule_id)
            .map_err(FpPromoteError::Pipeline)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fp_threshold_blocks_promote() {
        let mut p = PromotePipeline::default();
        p.submit_candidate("DET-FP", "event:noise");
        let gate = FpGate { max_fp_rate: 0.05 };
        let stats = FpStats {
            true_positives: 92,
            false_positives: 8,
        };
        assert!((stats.fp_rate() - 0.08).abs() < 1e-9);
        match gate.maybe_promote(&mut p, "DET-FP", stats) {
            Err(FpPromoteError::FpTooHigh { rate, max }) => {
                assert!((rate - 0.08).abs() < 1e-9);
                assert!((max - 0.05).abs() < 1e-9);
            }
            other => panic!("expected FpTooHigh, got {other:?}"),
        }
        assert_eq!(p.staging.len(), 1);
        assert!(p.prod.is_empty());
    }

    #[test]
    fn low_fp_allows_promote() {
        let mut p = PromotePipeline::default();
        p.submit_candidate("DET-OK", "event:auth_fail");
        let gate = FpGate { max_fp_rate: 0.05 };
        let stats = FpStats {
            true_positives: 98,
            false_positives: 2,
        };
        gate.maybe_promote(&mut p, "DET-OK", stats).unwrap();
        assert!(p.staging.is_empty());
        assert_eq!(p.prod.len(), 1);
    }
}
