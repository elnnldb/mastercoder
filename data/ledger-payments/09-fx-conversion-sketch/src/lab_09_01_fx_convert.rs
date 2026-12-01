//! Lab 09-01 — FX conversion with rate table and rounding
//!
//! **WHY:** Cross-currency settlement needs deterministic minor-unit math.
//! Rates are stored as micro-units (1e6); rounding mode must be explicit.
//! **WORKED EXAMPLE:** 100 USD→EUR at 0.90 (900_000 e6), RoundHalfUp → 90.
//! Unknown pair → UnknownPair.
//! **HARD MODE:** Wipe; rebuild `FxBook::convert`.
//! NO PAN — currency ISO codes + minor units only.

use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoundMode {
    Floor,
    Ceil,
    Trunc,
    HalfUp,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FxErr {
    NonPositiveAmount,
    NonPositiveRate,
    UnknownPair { base: String, quote: String },
    SameCurrency,
    Overflow,
}

#[derive(Debug, Default, Clone)]
pub struct FxBook {
    /// key "BASE/QUOTE" → rate in 1e6 fixed point (quote per 1 base)
    rates: BTreeMap<String, i64>,
}

impl FxBook {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_rate(&mut self, base: &str, quote: &str, rate_e6: i64) -> Result<(), FxErr> {
        if rate_e6 <= 0 {
            return Err(FxErr::NonPositiveRate);
        }
        if base == quote {
            return Err(FxErr::SameCurrency);
        }
        self.rates
            .insert(format!("{base}/{quote}"), rate_e6);
        Ok(())
    }

    pub fn convert(
        &self,
        amount_minor: i64,
        base: &str,
        quote: &str,
        mode: RoundMode,
    ) -> Result<i64, FxErr> {
        if amount_minor <= 0 {
            return Err(FxErr::NonPositiveAmount);
        }
        if base == quote {
            return Err(FxErr::SameCurrency);
        }
        let key = format!("{base}/{quote}");
        let rate = *self.rates.get(&key).ok_or_else(|| FxErr::UnknownPair {
            base: base.into(),
            quote: quote.into(),
        })?;
        convert_with_rate(amount_minor, rate, mode)
    }
}

pub fn convert_with_rate(amount: i64, rate_e6: i64, mode: RoundMode) -> Result<i64, FxErr> {
    if amount <= 0 {
        return Err(FxErr::NonPositiveAmount);
    }
    if rate_e6 <= 0 {
        return Err(FxErr::NonPositiveRate);
    }
    let prod = amount.checked_mul(rate_e6).ok_or(FxErr::Overflow)?;
    let q = 1_000_000i64;
    Ok(match mode {
        RoundMode::Floor | RoundMode::Trunc => prod / q,
        RoundMode::Ceil => {
            if prod % q == 0 {
                prod / q
            } else {
                prod / q + 1
            }
        }
        RoundMode::HalfUp => {
            let half = q / 2;
            (prod + half) / q
        }
    })
}

/// Legacy façade — truncating convert.
pub fn convert(amount: i64, rate_e6: i64) -> Option<i64> {
    convert_with_rate(amount, rate_e6, RoundMode::Trunc).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_convert_and_unknown() {
        let mut book = FxBook::new();
        book.set_rate("USD", "EUR", 900_000).unwrap();
        assert_eq!(
            book.convert(100, "USD", "EUR", RoundMode::HalfUp)
                .unwrap(),
            90
        );
        assert!(matches!(
            book.convert(100, "USD", "JPY", RoundMode::Floor),
            Err(FxErr::UnknownPair { .. })
        ));
    }

    #[test]
    fn rounding_modes() {
        // 1 * 1_500_001 / 1e6 → 1.500001
        assert_eq!(
            convert_with_rate(1, 1_500_001, RoundMode::Floor).unwrap(),
            1
        );
        assert_eq!(
            convert_with_rate(1, 1_500_001, RoundMode::Ceil).unwrap(),
            2
        );
        assert_eq!(
            convert_with_rate(1, 1_500_000, RoundMode::HalfUp).unwrap(),
            2
        );
        assert_eq!(convert(100, 1_500_000), Some(150));
    }

    #[test]
    fn rejects_bad_inputs() {
        assert_eq!(
            convert_with_rate(0, 1_000_000, RoundMode::Floor),
            Err(FxErr::NonPositiveAmount)
        );
        assert_eq!(
            convert_with_rate(10, 0, RoundMode::Floor),
            Err(FxErr::NonPositiveRate)
        );
        let mut book = FxBook::new();
        assert_eq!(book.set_rate("USD", "USD", 1), Err(FxErr::SameCurrency));
    }
}
