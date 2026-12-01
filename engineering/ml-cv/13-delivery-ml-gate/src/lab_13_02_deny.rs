//! Lab 13-02 — Explicit deny / ship decision wrapper
//!
//! **WHY:** Callers need a fail-closed `ship` API that never returns true on Blocked.
//! **WORKED EXAMPLE:** Blocked → ShipDenied with reasons; Release → Allowed.
//! **HARD MODE:** Wipe; rebuild ship_decision.

use crate::lab_13_01_gate::{evaluate, BlockReason, DeliveryChecklist, DeliveryDecision};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShipStatus {
    Allowed,
    Denied(Vec<BlockReason>),
}

pub fn ship(ok: bool) -> bool {
    ok
}

pub fn ship_decision(c: &DeliveryChecklist) -> ShipStatus {
    match evaluate(c) {
        DeliveryDecision::Release => ShipStatus::Allowed,
        DeliveryDecision::Blocked(rs) => ShipStatus::Denied(rs),
    }
}

pub fn assert_shippable(c: &DeliveryChecklist) -> Result<(), Vec<BlockReason>> {
    match ship_decision(c) {
        ShipStatus::Allowed => Ok(()),
        ShipStatus::Denied(rs) => Err(rs),
    }
}

/// Merge an override deny flag (e.g. security hold) onto checklist outcome.
pub fn ship_with_hold(c: &DeliveryChecklist, security_hold: bool) -> ShipStatus {
    if security_hold {
        return ShipStatus::Denied(vec![BlockReason::ProdPiiRisk]);
    }
    ship_decision(c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deny_false_ship() {
        assert!(!ship(false));
        assert!(ship(true));
    }

    #[test]
    fn ship_decision_maps_blocked() {
        let bad = DeliveryChecklist {
            split_ok: true,
            metrics_ok: true,
            card_ok: false,
            no_prod_pii: true,
            eval_folds: 2,
        };
        assert_eq!(
            ship_decision(&bad),
            ShipStatus::Denied(vec![BlockReason::CardIncomplete])
        );
        assert!(assert_shippable(&bad).is_err());
        let good = DeliveryChecklist {
            split_ok: true,
            metrics_ok: true,
            card_ok: true,
            no_prod_pii: true,
            eval_folds: 2,
        };
        assert_eq!(ship_decision(&good), ShipStatus::Allowed);
        assert!(assert_shippable(&good).is_ok());
        assert!(matches!(
            ship_with_hold(&good, true),
            ShipStatus::Denied(_)
        ));
    }
}
