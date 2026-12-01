//! Lab 13-01 — ML delivery gate checklist
//!
//! **WHY:** Ship requires split hygiene, metrics floor, and model card — all three.
//! **WORKED EXAMPLE:** All flags true → Release; any false → Blocked with reason list.
//! **HARD MODE:** Wipe; rebuild DeliveryChecklist::evaluate.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeliveryChecklist {
    pub split_ok: bool,
    pub metrics_ok: bool,
    pub card_ok: bool,
    pub no_prod_pii: bool,
    pub eval_folds: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BlockReason {
    SplitInvalid,
    MetricsBelowFloor,
    CardIncomplete,
    ProdPiiRisk,
    InsufficientFolds,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeliveryDecision {
    Release,
    Blocked(Vec<BlockReason>),
}

/// Legacy façade struct.
pub struct G {
    pub split: bool,
    pub metrics: bool,
    pub card: bool,
}

pub fn release(g: G) -> bool {
    evaluate(&DeliveryChecklist {
        split_ok: g.split,
        metrics_ok: g.metrics,
        card_ok: g.card,
        no_prod_pii: true,
        eval_folds: 2,
    }) == DeliveryDecision::Release
}

pub fn evaluate(c: &DeliveryChecklist) -> DeliveryDecision {
    let mut reasons = Vec::new();
    if !c.split_ok {
        reasons.push(BlockReason::SplitInvalid);
    }
    if !c.metrics_ok {
        reasons.push(BlockReason::MetricsBelowFloor);
    }
    if !c.card_ok {
        reasons.push(BlockReason::CardIncomplete);
    }
    if !c.no_prod_pii {
        reasons.push(BlockReason::ProdPiiRisk);
    }
    if c.eval_folds < 2 {
        reasons.push(BlockReason::InsufficientFolds);
    }
    if reasons.is_empty() {
        DeliveryDecision::Release
    } else {
        DeliveryDecision::Blocked(reasons)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_when_all_green() {
        let c = DeliveryChecklist {
            split_ok: true,
            metrics_ok: true,
            card_ok: true,
            no_prod_pii: true,
            eval_folds: 3,
        };
        assert_eq!(evaluate(&c), DeliveryDecision::Release);
        assert!(release(G {
            split: true,
            metrics: true,
            card: true
        }));
    }

    #[test]
    fn collects_multiple_block_reasons() {
        let c = DeliveryChecklist {
            split_ok: false,
            metrics_ok: false,
            card_ok: true,
            no_prod_pii: false,
            eval_folds: 1,
        };
        match evaluate(&c) {
            DeliveryDecision::Blocked(rs) => {
                assert!(rs.contains(&BlockReason::SplitInvalid));
                assert!(rs.contains(&BlockReason::MetricsBelowFloor));
                assert!(rs.contains(&BlockReason::ProdPiiRisk));
                assert!(rs.contains(&BlockReason::InsufficientFolds));
            }
            DeliveryDecision::Release => panic!("expected block"),
        }
        assert!(!release(G {
            split: true,
            metrics: false,
            card: true
        }));
    }
}
