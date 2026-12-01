//! Lab 00-01 — balanced books + ISO currency allowlist
//!
//! **WHY:** A ledger line set is only postable when total debits equal total
//! credits *and* every currency is on an explicit ISO-4217 allowlist. Silent
//! acceptance of unknown currencies or unbalanced legs corrupts books.
//! **WORKED EXAMPLE:** Two lines USD debit 1000 / credit 1000 → Ok; EUR when
//! only USD/GBP allowed → CurrencyNotAllowed; debit≠credit → Unbalanced.
//! **HARD MODE:** Wipe; rebuild `assert_balanced` + allowlist check.

/// Currencies this ledger is cleared to book (subset of ISO-4217).
pub const ALLOWED_CURRENCIES: &[&str] = &["USD", "EUR", "GBP", "JPY", "CAD", "AUD"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JournalLine {
    pub account: String,
    pub currency: String,
    pub debit_minor: i64,
    pub credit_minor: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BalanceErr {
    EmptyJournal,
    Unbalanced { debit_sum: i64, credit_sum: i64 },
    CurrencyNotAllowed(String),
    MixedCurrency,
    NegativeAmount,
    BothSidesSet,
}

pub fn currency_allowed(code: &str) -> bool {
    ALLOWED_CURRENCIES.iter().any(|c| *c == code)
}

/// Validate journal lines: allowlisted single currency, non-negative exclusive
/// sides, and debit_sum == credit_sum.
pub fn assert_balanced(lines: &[JournalLine]) -> Result<(), BalanceErr> {
    if lines.is_empty() {
        return Err(BalanceErr::EmptyJournal);
    }
    let mut debit_sum: i64 = 0;
    let mut credit_sum: i64 = 0;
    let mut currency: Option<&str> = None;
    for line in lines {
        if !currency_allowed(&line.currency) {
            return Err(BalanceErr::CurrencyNotAllowed(line.currency.clone()));
        }
        match currency {
            None => currency = Some(&line.currency),
            Some(c) if c != line.currency => return Err(BalanceErr::MixedCurrency),
            Some(_) => {}
        }
        if line.debit_minor < 0 || line.credit_minor < 0 {
            return Err(BalanceErr::NegativeAmount);
        }
        if line.debit_minor > 0 && line.credit_minor > 0 {
            return Err(BalanceErr::BothSidesSet);
        }
        debit_sum = debit_sum.saturating_add(line.debit_minor);
        credit_sum = credit_sum.saturating_add(line.credit_minor);
    }
    if debit_sum != credit_sum {
        return Err(BalanceErr::Unbalanced {
            debit_sum,
            credit_sum,
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(acct: &str, ccy: &str, d: i64, c: i64) -> JournalLine {
        JournalLine {
            account: acct.into(),
            currency: ccy.into(),
            debit_minor: d,
            credit_minor: c,
        }
    }

    #[test]
    fn balanced_usd_ok() {
        let lines = vec![
            line("1000", "USD", 2500, 0),
            line("4000", "USD", 0, 2500),
        ];
        assert_eq!(assert_balanced(&lines), Ok(()));
    }

    #[test]
    fn rejects_unknown_currency() {
        let lines = vec![
            line("1000", "XYZ", 10, 0),
            line("4000", "XYZ", 0, 10),
        ];
        assert!(matches!(
            assert_balanced(&lines),
            Err(BalanceErr::CurrencyNotAllowed(_))
        ));
    }

    #[test]
    fn rejects_unbalanced() {
        let lines = vec![line("1000", "USD", 100, 0)];
        assert!(matches!(
            assert_balanced(&lines),
            Err(BalanceErr::Unbalanced { .. })
        ));
    }
}
