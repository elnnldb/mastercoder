//! Lab 07-01 — capture amount caps
//!
//! **WHY:** Capture cannot exceed authorized amount, must match currency, and
//! must be > 0. Over-capture is a money-creation bug.
//! **WORKED EXAMPLE:** Auth 1000 USD, capture 800 → remaining 200; capture
//! 300 more fails CapExceeded; EUR capture vs USD auth → CurrencyMismatch.
//! **HARD MODE:** Wipe; rebuild `CaptureBook::capture`.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Authorization {
    pub amount_minor: i64,
    pub currency: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CaptureErr {
    CapExceeded { requested: i64, remaining: i64 },
    CurrencyMismatch { expected: String, got: String },
    NonPositive,
    AlreadyVoided,
}

#[derive(Debug, Clone)]
pub struct CaptureBook {
    auth: Authorization,
    captured: i64,
    voided: bool,
}

impl CaptureBook {
    pub fn new(auth: Authorization) -> Self {
        Self {
            auth,
            captured: 0,
            voided: false,
        }
    }

    pub fn remaining(&self) -> i64 {
        self.auth.amount_minor.saturating_sub(self.captured)
    }

    pub fn captured_total(&self) -> i64 {
        self.captured
    }

    pub fn void(&mut self) -> Result<(), CaptureErr> {
        if self.voided {
            return Err(CaptureErr::AlreadyVoided);
        }
        self.voided = true;
        Ok(())
    }

    pub fn capture(&mut self, amount: i64, currency: &str) -> Result<i64, CaptureErr> {
        if self.voided {
            return Err(CaptureErr::AlreadyVoided);
        }
        if amount <= 0 {
            return Err(CaptureErr::NonPositive);
        }
        if currency != self.auth.currency {
            return Err(CaptureErr::CurrencyMismatch {
                expected: self.auth.currency.clone(),
                got: currency.to_string(),
            });
        }
        let rem = self.remaining();
        if amount > rem {
            return Err(CaptureErr::CapExceeded {
                requested: amount,
                remaining: rem,
            });
        }
        self.captured += amount;
        Ok(self.captured)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn auth(amt: i64, ccy: &str) -> Authorization {
        Authorization {
            amount_minor: amt,
            currency: ccy.into(),
        }
    }

    #[test]
    fn partial_then_full_capture() {
        let mut book = CaptureBook::new(auth(1000, "USD"));
        assert_eq!(book.capture(800, "USD").unwrap(), 800);
        assert_eq!(book.remaining(), 200);
        assert_eq!(book.capture(200, "USD").unwrap(), 1000);
        assert_eq!(book.remaining(), 0);
    }

    #[test]
    fn rejects_over_capture_and_currency() {
        let mut book = CaptureBook::new(auth(500, "USD"));
        book.capture(400, "USD").unwrap();
        assert!(matches!(
            book.capture(200, "USD"),
            Err(CaptureErr::CapExceeded { .. })
        ));
        assert!(matches!(
            book.capture(50, "EUR"),
            Err(CaptureErr::CurrencyMismatch { .. })
        ));
    }

    #[test]
    fn void_blocks_capture() {
        let mut book = CaptureBook::new(auth(100, "GBP"));
        book.void().unwrap();
        assert!(matches!(
            book.capture(10, "GBP"),
            Err(CaptureErr::AlreadyVoided)
        ));
    }
}
