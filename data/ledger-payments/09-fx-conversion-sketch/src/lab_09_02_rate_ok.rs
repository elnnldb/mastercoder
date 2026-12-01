//! Lab 09-02 — FX rate allowlist and sanity bounds
//!
//! **WHY:** Garbage rates (0, negative, absurd spikes) corrupt settlement.
//! Validate pair format, positivity, and optional max deviation from mid.
//! **WORKED EXAMPLE:** USD/EUR 900_000 ok; 0 reject; pair "USDEUR" malformed.
//! **HARD MODE:** Wipe; rebuild `validate_rate`.
//! NO PAN — ISO currency codes only.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RateErr {
    NonPositive,
    MalformedPair,
    UnknownCurrency(String),
    DeviationTooHigh { rate_e6: i64, mid_e6: i64 },
}

const ALLOWED: &[&str] = &["USD", "EUR", "GBP", "JPY", "CHF", "CAD", "AUD"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FxPair {
    pub base: String,
    pub quote: String,
}

impl FxPair {
    pub fn parse(s: &str) -> Result<Self, RateErr> {
        let parts: Vec<_> = s.split('/').collect();
        if parts.len() != 2 {
            return Err(RateErr::MalformedPair);
        }
        let (base, quote) = (parts[0].trim(), parts[1].trim());
        if base.is_empty() || quote.is_empty() || base == quote {
            return Err(RateErr::MalformedPair);
        }
        currency_ok(base)?;
        currency_ok(quote)?;
        Ok(Self {
            base: base.into(),
            quote: quote.into(),
        })
    }

    pub fn key(&self) -> String {
        format!("{}/{}", self.base, self.quote)
    }
}

pub fn currency_ok(code: &str) -> Result<(), RateErr> {
    if ALLOWED.contains(&code) {
        Ok(())
    } else {
        Err(RateErr::UnknownCurrency(code.into()))
    }
}

/// Legacy façade.
pub fn rate_ok(rate_e6: i64) -> bool {
    rate_e6 > 0
}

pub fn validate_rate(rate_e6: i64) -> Result<i64, RateErr> {
    if rate_e6 <= 0 {
        Err(RateErr::NonPositive)
    } else {
        Ok(rate_e6)
    }
}

/// Reject rates more than `max_bps` away from mid (100 bps = 1%).
pub fn within_band(rate_e6: i64, mid_e6: i64, max_bps: i64) -> Result<(), RateErr> {
    validate_rate(rate_e6)?;
    validate_rate(mid_e6)?;
    if max_bps < 0 {
        return Err(RateErr::NonPositive);
    }
    let diff = (rate_e6 - mid_e6).abs();
    let allowed = mid_e6.saturating_mul(max_bps) / 10_000;
    if diff > allowed {
        return Err(RateErr::DeviationTooHigh { rate_e6, mid_e6 });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pair_parse_and_currencies() {
        let p = FxPair::parse("USD/EUR").unwrap();
        assert_eq!(p.key(), "USD/EUR");
        assert_eq!(FxPair::parse("USDEUR"), Err(RateErr::MalformedPair));
        assert_eq!(FxPair::parse("USD/USD"), Err(RateErr::MalformedPair));
        assert!(matches!(
            FxPair::parse("USD/XXX"),
            Err(RateErr::UnknownCurrency(_))
        ));
    }

    #[test]
    fn rate_positive_legacy() {
        assert!(rate_ok(1));
        assert!(!rate_ok(0));
        assert_eq!(validate_rate(42).unwrap(), 42);
        assert_eq!(validate_rate(-1), Err(RateErr::NonPositive));
    }

    #[test]
    fn band_check() {
        // mid 1_000_000, ± 2% = 20_000
        within_band(1_010_000, 1_000_000, 200).unwrap();
        assert_eq!(
            within_band(1_050_000, 1_000_000, 200),
            Err(RateErr::DeviationTooHigh {
                rate_e6: 1_050_000,
                mid_e6: 1_000_000
            })
        );
    }
}
