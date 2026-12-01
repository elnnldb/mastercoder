//! Lab 13-01 — blockchain delivery gate checklist
//!
//! **WHY:** Shipping a chain/client without link, merkle, and UTXO/nonce
//! invariants is reckless. The gate enumerates must-pass checks and fails
//! closed with a list of missing gates.
//! **WORKED EXAMPLE:** all true → Ready; merkle false → Blocked(["merkle"]).
//! **HARD MODE:** Wipe; rebuild `DeliveryGate::evaluate`.
//! DEFENSIVE LAB — release checklist only.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChainGates {
    pub linked: bool,
    pub merkle: bool,
    pub nonce_or_utxo: bool,
    pub fee_policy: bool,
    pub reorg_cap: bool,
}

impl ChainGates {
    pub fn all_clear() -> Self {
        Self {
            linked: true,
            merkle: true,
            nonce_or_utxo: true,
            fee_policy: true,
            reorg_cap: true,
        }
    }

    pub fn missing(&self) -> Vec<&'static str> {
        let mut m = Vec::new();
        if !self.linked {
            m.push("linked");
        }
        if !self.merkle {
            m.push("merkle");
        }
        if !self.nonce_or_utxo {
            m.push("nonce_or_utxo");
        }
        if !self.fee_policy {
            m.push("fee_policy");
        }
        if !self.reorg_cap {
            m.push("reorg_cap");
        }
        m
    }

    pub fn pass_count(&self) -> usize {
        [
            self.linked,
            self.merkle,
            self.nonce_or_utxo,
            self.fee_policy,
            self.reorg_cap,
        ]
        .iter()
        .filter(|&&b| b)
        .count()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GateVerdict {
    Ready,
    Blocked(Vec<&'static str>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeliveryGate {
    pub require_all: bool,
}

impl DeliveryGate {
    pub fn strict() -> Self {
        Self { require_all: true }
    }

    pub fn evaluate(&self, g: &ChainGates) -> GateVerdict {
        let missing = g.missing();
        if missing.is_empty() {
            GateVerdict::Ready
        } else if self.require_all {
            GateVerdict::Blocked(missing)
        } else if g.linked && g.merkle && g.nonce_or_utxo {
            // Soft mode: core three sufficient
            GateVerdict::Ready
        } else {
            GateVerdict::Blocked(missing)
        }
    }
}

/// Legacy façade.
pub fn release(g: ChainGates) -> bool {
    matches!(DeliveryGate::strict().evaluate(&g), GateVerdict::Ready)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_clear_ready() {
        let g = ChainGates::all_clear();
        assert_eq!(g.pass_count(), 5);
        assert_eq!(
            DeliveryGate::strict().evaluate(&g),
            GateVerdict::Ready
        );
        assert!(release(g));
    }

    #[test]
    fn lists_missing_gates() {
        let g = ChainGates {
            linked: true,
            merkle: false,
            nonce_or_utxo: true,
            fee_policy: false,
            reorg_cap: true,
        };
        assert_eq!(g.missing(), vec!["merkle", "fee_policy"]);
        match DeliveryGate::strict().evaluate(&g) {
            GateVerdict::Blocked(m) => assert_eq!(m, vec!["merkle", "fee_policy"]),
            other => panic!("{other:?}"),
        }
        assert!(!release(g));
    }

    #[test]
    fn soft_mode_allows_core_three() {
        let g = ChainGates {
            linked: true,
            merkle: true,
            nonce_or_utxo: true,
            fee_policy: false,
            reorg_cap: false,
        };
        let soft = DeliveryGate { require_all: false };
        assert_eq!(soft.evaluate(&g), GateVerdict::Ready);
        let broken = ChainGates {
            linked: false,
            ..g
        };
        assert!(matches!(soft.evaluate(&broken), GateVerdict::Blocked(_)));
    }
}
