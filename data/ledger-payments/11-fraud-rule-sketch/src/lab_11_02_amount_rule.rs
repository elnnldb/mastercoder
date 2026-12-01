//! Lab 11-02 — single-tx amount and currency fraud gates
//!
//! **WHY:** Hard per-transaction ceilings catch stolen-credential high-ticket
//! attempts before authorization. Currency must be on allowlist.
//! **WORKED EXAMPLE:** max=500 USD; 1000 → DenyAmount; currency "XXX" → BadCcy.
//! **HARD MODE:** Wipe; rebuild `AmountRule::check`.
//! NO PAN.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AmountRuleErr {
    BadConfig,
    DenyAmount { amount: i64, max: i64 },
    BadCurrency(String),
    NonPositiveAmount,
}

const ALLOWED_CCY: &[&str] = &["USD", "EUR", "GBP", "JPY"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AmountRule {
    pub max_amount: i64,
    pub allowed: Vec<String>,
}

impl AmountRule {
    pub fn new(max_amount: i64) -> Result<Self, AmountRuleErr> {
        if max_amount <= 0 {
            return Err(AmountRuleErr::BadConfig);
        }
        Ok(Self {
            max_amount,
            allowed: ALLOWED_CCY.iter().map(|s| (*s).to_string()).collect(),
        })
    }

    pub fn check(&self, amount: i64, currency: &str) -> Result<(), AmountRuleErr> {
        if amount <= 0 {
            return Err(AmountRuleErr::NonPositiveAmount);
        }
        if !self.allowed.iter().any(|c| c == currency) {
            return Err(AmountRuleErr::BadCurrency(currency.into()));
        }
        if amount > self.max_amount {
            return Err(AmountRuleErr::DenyAmount {
                amount,
                max: self.max_amount,
            });
        }
        Ok(())
    }

    /// Soft warn band: between warn_floor and max (inclusive of floor).
    pub fn in_warn_band(&self, amount: i64, warn_floor: i64) -> bool {
        warn_floor > 0 && amount >= warn_floor && amount <= self.max_amount
    }
}

/// Legacy façade.
pub fn deny_amount(amount: i64, max: i64) -> bool {
    amount > max
}

pub fn multi_rule_trip(amount: i64, max: i64, count: u32, max_count: u32) -> bool {
    deny_amount(amount, max) || count > max_count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_under_max_allowed_ccy() {
        let r = AmountRule::new(500).unwrap();
        r.check(500, "USD").unwrap();
        r.check(1, "EUR").unwrap();
        assert!(!deny_amount(100, 500));
    }

    #[test]
    fn denies_over_max_and_bad_ccy() {
        let r = AmountRule::new(500).unwrap();
        assert_eq!(
            r.check(1000, "USD"),
            Err(AmountRuleErr::DenyAmount {
                amount: 1000,
                max: 500
            })
        );
        assert!(deny_amount(1000, 500));
        assert!(matches!(
            r.check(10, "XXX"),
            Err(AmountRuleErr::BadCurrency(_))
        ));
        assert_eq!(r.check(0, "USD"), Err(AmountRuleErr::NonPositiveAmount));
    }

    #[test]
    fn warn_band_and_combo() {
        let r = AmountRule::new(1000).unwrap();
        assert!(r.in_warn_band(800, 750));
        assert!(!r.in_warn_band(700, 750));
        assert!(multi_rule_trip(50, 100, 9, 5));
        assert!(!multi_rule_trip(50, 100, 2, 5));
        assert_eq!(AmountRule::new(0), Err(AmountRuleErr::BadConfig));
    }
}
