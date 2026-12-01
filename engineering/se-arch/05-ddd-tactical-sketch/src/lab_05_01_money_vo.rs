//! Lab 05-01 — Money value object
//!
//! **WHY:** Floats for money are bugs. Immutable VO with currency + integer cents.
//! **WORKED EXAMPLE:** 10.00 USD + 2.50 USD = 12.50; currency mismatch raises.
//! **HARD MODE:** blank and rebuild.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Money {
    cents: i64,
    currency: String,
}

impl Money {
    pub fn new(cents: i64, currency: &str) -> Result<Self, &'static str> {
        if cents < 0 {
            return Err("negative");
        }
        if currency.len() != 3 {
            return Err("currency");
        }
        Ok(Self { cents, currency: currency.to_string() })
    }

    pub fn cents(&self) -> i64 { self.cents }
    pub fn currency(&self) -> &str { &self.currency }

    pub fn add(&self, other: &Money) -> Result<Money, &'static str> {
        if self.currency != other.currency {
            return Err("currency mismatch");
        }
        Money::new(self.cents + other.cents, &self.currency)
    }

    pub fn format(&self) -> String {
        format!("{:.2} {}", self.cents as f64 / 100.0, self.currency)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add() {
        let a = Money::new(1000, "USD").unwrap();
        let b = Money::new(250, "USD").unwrap();
        let sum = a.add(&b).unwrap();
        assert_eq!(sum.cents(), 1250);
        assert_eq!(sum.format(), "12.50 USD");
    }

    #[test]
    fn mismatch() {
        assert!(Money::new(1, "USD").unwrap().add(&Money::new(1, "EUR").unwrap()).is_err());
    }
}
