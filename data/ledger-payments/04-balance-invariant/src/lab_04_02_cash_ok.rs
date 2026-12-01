//! Lab 04-02 — trial balance must net to zero
//!
//! **WHY:** Across the full chart, Σ debit balances − Σ credit balances (or
//! signed sum of all accounts under debit-normal convention) must be zero.
//! A non-zero trial balance proves a broken post somewhere.
//! **WORKED EXAMPLE:** cash=+100, revenue=-100 → trial ok (0). cash=+100 alone
//! → BrokenTrial { net: 100 }.
//! **HARD MODE:** Wipe; rebuild `trial_balance`.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrialErr {
    BrokenTrial { net: i64 },
    EmptyChart,
}

/// Signed balances (debit-positive). Trial balance net = sum of all balances.
pub fn trial_net(balances: &BTreeMap<String, i64>) -> i64 {
    balances.values().copied().sum()
}

pub fn assert_trial_zero(balances: &BTreeMap<String, i64>) -> Result<(), TrialErr> {
    if balances.is_empty() {
        return Err(TrialErr::EmptyChart);
    }
    let net = trial_net(balances);
    if net != 0 {
        return Err(TrialErr::BrokenTrial { net });
    }
    Ok(())
}

/// Split signed map into debit-side and credit-side absolute totals.
pub fn debit_credit_totals(balances: &BTreeMap<String, i64>) -> (i64, i64) {
    let mut debits = 0i64;
    let mut credits = 0i64;
    for &v in balances.values() {
        if v >= 0 {
            debits += v;
        } else {
            credits += -v;
        }
    }
    (debits, credits)
}

pub fn cash_position_ok(balances: &BTreeMap<String, i64>, cash_account: &str) -> bool {
    assert_trial_zero(balances).is_ok() && balances.contains_key(cash_account)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trial_balance_zero_when_books_balanced() {
        let mut m = BTreeMap::new();
        m.insert("cash".into(), 250);
        m.insert("ar".into(), 50);
        m.insert("revenue".into(), -300);
        assert_eq!(trial_net(&m), 0);
        assert_eq!(assert_trial_zero(&m), Ok(()));
        let (d, c) = debit_credit_totals(&m);
        assert_eq!(d, c);
        assert!(cash_position_ok(&m, "cash"));
    }

    #[test]
    fn broken_trial_detected() {
        let mut m = BTreeMap::new();
        m.insert("cash".into(), 100);
        assert!(matches!(
            assert_trial_zero(&m),
            Err(TrialErr::BrokenTrial { net: 100 })
        ));
        assert!(!cash_position_ok(&m, "cash"));
    }

    #[test]
    fn empty_chart_err() {
        let m = BTreeMap::new();
        assert_eq!(assert_trial_zero(&m), Err(TrialErr::EmptyChart));
    }
}
