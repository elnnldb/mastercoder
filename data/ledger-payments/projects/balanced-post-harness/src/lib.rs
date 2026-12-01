//! Capstone harness — atomic balanced double-entry posts
//!
//! Rejects unbalanced journals and applies all-or-nothing to an in-memory
//! CoA balance map. NO PAN / card data — account codes + minor units only.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PostErr {
    Empty,
    Unbalanced { debits: i64, credits: i64 },
    NegativeAmount,
    BothSides,
    EmptyAccount,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Leg {
    pub account: String,
    pub debit: i64,
    pub credit: i64,
}

#[derive(Debug, Default, Clone)]
pub struct BalancedLedger {
    balances: BTreeMap<String, i64>,
    posts: usize,
}

impl BalancedLedger {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn balance_of(&self, account: &str) -> i64 {
        *self.balances.get(account).unwrap_or(&0)
    }

    pub fn post_count(&self) -> usize {
        self.posts
    }

    pub fn trial_balance(&self) -> i64 {
        self.balances.values().sum()
    }

    pub fn post(&mut self, legs: &[Leg]) -> Result<(), PostErr> {
        validate(legs)?;
        let snapshot = self.balances.clone();
        for leg in legs {
            let e = self.balances.entry(leg.account.clone()).or_insert(0);
            *e = e.saturating_add(leg.debit).saturating_sub(leg.credit);
        }
        self.posts += 1;
        // Defense: if somehow unbalanced slipped through, roll back.
        let (d, c) = sum_sides(legs);
        if d != c {
            self.balances = snapshot;
            self.posts -= 1;
            return Err(PostErr::Unbalanced {
                debits: d,
                credits: c,
            });
        }
        Ok(())
    }
}

fn sum_sides(legs: &[Leg]) -> (i64, i64) {
    (
        legs.iter().map(|l| l.debit).sum(),
        legs.iter().map(|l| l.credit).sum(),
    )
}

pub fn validate(legs: &[Leg]) -> Result<(), PostErr> {
    if legs.is_empty() {
        return Err(PostErr::Empty);
    }
    for leg in legs {
        if leg.account.trim().is_empty() {
            return Err(PostErr::EmptyAccount);
        }
        if leg.debit < 0 || leg.credit < 0 {
            return Err(PostErr::NegativeAmount);
        }
        if leg.debit > 0 && leg.credit > 0 {
            return Err(PostErr::BothSides);
        }
    }
    let (d, c) = sum_sides(legs);
    if d != c {
        return Err(PostErr::Unbalanced {
            debits: d,
            credits: c,
        });
    }
    Ok(())
}

/// Legacy façade.
pub fn balanced(debits: &[i64], credits: &[i64]) -> bool {
    debits.iter().sum::<i64>() == credits.iter().sum::<i64>()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn leg(acct: &str, d: i64, c: i64) -> Leg {
        Leg {
            account: acct.into(),
            debit: d,
            credit: c,
        }
    }

    #[test]
    fn posts_balanced_journal() {
        let mut led = BalancedLedger::new();
        led.post(&[leg("cash", 100, 0), leg("revenue", 0, 100)])
            .unwrap();
        assert_eq!(led.balance_of("cash"), 100);
        assert_eq!(led.balance_of("revenue"), -100);
        assert_eq!(led.trial_balance(), 0);
        assert_eq!(led.post_count(), 1);
        assert!(balanced(&[10, 0], &[0, 10]));
    }

    #[test]
    fn rejects_unbalanced_without_mutation() {
        let mut led = BalancedLedger::new();
        let err = led.post(&[leg("cash", 50, 0)]);
        assert_eq!(
            err,
            Err(PostErr::Unbalanced {
                debits: 50,
                credits: 0
            })
        );
        assert_eq!(led.post_count(), 0);
        assert_eq!(led.balance_of("cash"), 0);
        assert!(!balanced(&[10], &[0]));
    }

    #[test]
    fn rejects_both_sides_and_empty() {
        assert_eq!(
            validate(&[leg("a", 1, 1)]),
            Err(PostErr::BothSides)
        );
        assert_eq!(validate(&[]), Err(PostErr::Empty));
        assert_eq!(
            validate(&[leg("", 1, 0), leg("x", 0, 1)]),
            Err(PostErr::EmptyAccount)
        );
    }
}
