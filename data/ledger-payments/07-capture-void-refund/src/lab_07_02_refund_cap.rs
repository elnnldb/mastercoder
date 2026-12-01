//! Lab 07-02 — refund ≤ captured with currency match
//!
//! **WHY:** Refunds cannot exceed net captured funds. Currency must match the
//! capture currency. Partial refunds accumulate until the cap.
//! **WORKED EXAMPLE:** Captured 1000, refund 300 → ok remaining 700; refund
//! 800 → RefundExceeded; wrong currency → mismatch.
//! **HARD MODE:** Wipe; rebuild `RefundLedger::refund`.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefundErr {
    RefundExceeded { requested: i64, refundable: i64 },
    CurrencyMismatch { expected: String, got: String },
    NonPositive,
    NothingCaptured,
}

#[derive(Debug, Clone)]
pub struct RefundLedger {
    currency: String,
    captured: i64,
    refunded: i64,
}

impl RefundLedger {
    pub fn from_capture(currency: impl Into<String>, captured: i64) -> Result<Self, RefundErr> {
        if captured <= 0 {
            return Err(RefundErr::NothingCaptured);
        }
        Ok(Self {
            currency: currency.into(),
            captured,
            refunded: 0,
        })
    }

    pub fn refundable(&self) -> i64 {
        self.captured.saturating_sub(self.refunded)
    }

    pub fn refunded_total(&self) -> i64 {
        self.refunded
    }

    pub fn refund(&mut self, amount: i64, currency: &str) -> Result<i64, RefundErr> {
        if amount <= 0 {
            return Err(RefundErr::NonPositive);
        }
        if currency != self.currency {
            return Err(RefundErr::CurrencyMismatch {
                expected: self.currency.clone(),
                got: currency.to_string(),
            });
        }
        let left = self.refundable();
        if amount > left {
            return Err(RefundErr::RefundExceeded {
                requested: amount,
                refundable: left,
            });
        }
        self.refunded += amount;
        Ok(self.refunded)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partial_refunds_within_cap() {
        let mut rl = RefundLedger::from_capture("USD", 1000).unwrap();
        assert_eq!(rl.refund(300, "USD").unwrap(), 300);
        assert_eq!(rl.refundable(), 700);
        assert_eq!(rl.refund(700, "USD").unwrap(), 1000);
        assert_eq!(rl.refundable(), 0);
    }

    #[test]
    fn rejects_over_refund_and_currency() {
        let mut rl = RefundLedger::from_capture("EUR", 500).unwrap();
        rl.refund(200, "EUR").unwrap();
        assert!(matches!(
            rl.refund(400, "EUR"),
            Err(RefundErr::RefundExceeded { .. })
        ));
        assert!(matches!(
            rl.refund(10, "USD"),
            Err(RefundErr::CurrencyMismatch { .. })
        ));
    }

    #[test]
    fn nothing_captured() {
        assert!(matches!(
            RefundLedger::from_capture("USD", 0),
            Err(RefundErr::NothingCaptured)
        ));
    }
}
