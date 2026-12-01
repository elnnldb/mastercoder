//! Lab 01-02 — stage order validate
//!
//! **WHY:** Out-of-order pipelines skip gates (e.g. deploy before scan).
//! **WORKED EXAMPLE:** Validate non-decreasing Stage order.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / AUTHORIZED LAB ONLY — supply-chain policy sketches.


use crate::lab_01_01_stage_ir::Stage;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderError {
    Empty,
    OutOfOrder,
}

pub fn validate_order(stages: &[Stage]) -> Result<(), OrderError> {
    if stages.is_empty() {
        return Err(OrderError::Empty);
    }
    for w in stages.windows(2) {
        if w[0] > w[1] {
            return Err(OrderError::OutOfOrder);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_fails() {
        assert_eq!(validate_order(&[]), Err(OrderError::Empty));
    }

    #[test]
    fn canonical_ok() {
        let s = vec![
            Stage::Checkout,
            Stage::Build,
            Stage::Test,
            Stage::Scan,
            Stage::Sign,
            Stage::Deploy,
        ];
        assert!(validate_order(&s).is_ok());
    }

    #[test]
    fn deploy_before_scan_fails() {
        let bad = vec![Stage::Checkout, Stage::Deploy, Stage::Scan];
        assert_eq!(validate_order(&bad), Err(OrderError::OutOfOrder));
    }
}

