//! Lab 13-01 — ledger delivery checklist
//!
//! **WHY:** Payment ledgers must not ship without balanced books, idempotency,
//! and clean reconciliation. Gate enumerates required checks.
//! **WORKED EXAMPLE:** all flags true → Ready; recon_clean false → Blocked.
//! **HARD MODE:** Wipe; rebuild `LedgerDeliveryGate::evaluate`.
//! NO PAN storage.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gates {
    pub balanced: bool,
    pub idempotent: bool,
    pub recon_clean: bool,
    pub no_pan: bool,
    pub currency_allowlist: bool,
}

impl Gates {
    pub fn all_clear() -> Self {
        Self {
            balanced: true,
            idempotent: true,
            recon_clean: true,
            no_pan: true,
            currency_allowlist: true,
        }
    }

    pub fn missing(&self) -> Vec<&'static str> {
        let mut m = Vec::new();
        if !self.balanced {
            m.push("balanced");
        }
        if !self.idempotent {
            m.push("idempotent");
        }
        if !self.recon_clean {
            m.push("recon_clean");
        }
        if !self.no_pan {
            m.push("no_pan");
        }
        if !self.currency_allowlist {
            m.push("currency_allowlist");
        }
        m
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChecklistVerdict {
    Ready,
    Blocked(Vec<&'static str>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LedgerDeliveryGate;

impl LedgerDeliveryGate {
    pub fn evaluate(g: &Gates) -> ChecklistVerdict {
        let missing = g.missing();
        if missing.is_empty() {
            ChecklistVerdict::Ready
        } else {
            ChecklistVerdict::Blocked(missing)
        }
    }
}

/// Legacy façade.
pub fn release_ok(g: Gates) -> bool {
    matches!(LedgerDeliveryGate::evaluate(&g), ChecklistVerdict::Ready)
}

pub fn required_names() -> &'static [&'static str] {
    &[
        "balanced",
        "idempotent",
        "recon_clean",
        "no_pan",
        "currency_allowlist",
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_clear_releases() {
        let g = Gates::all_clear();
        assert_eq!(LedgerDeliveryGate::evaluate(&g), ChecklistVerdict::Ready);
        assert!(release_ok(g));
        assert_eq!(required_names().len(), 5);
    }

    #[test]
    fn blocks_on_recon() {
        let g = Gates {
            recon_clean: false,
            ..Gates::all_clear()
        };
        assert!(!release_ok(g.clone()));
        match LedgerDeliveryGate::evaluate(&g) {
            ChecklistVerdict::Blocked(m) => assert_eq!(m, vec!["recon_clean"]),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn lists_multiple_missing() {
        let g = Gates {
            balanced: false,
            idempotent: true,
            recon_clean: false,
            no_pan: false,
            currency_allowlist: true,
        };
        assert_eq!(
            g.missing(),
            vec!["balanced", "recon_clean", "no_pan"]
        );
    }
}
