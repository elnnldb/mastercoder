//! Lab 01-01 — multi-leg atomic double-entry post
//!
//! **WHY:** A journal post must apply *all* legs or none. Partial application
//! (debit without matching credit) breaks the fundamental accounting equation.
//! **WORKED EXAMPLE:** Cash +100 / Revenue +100 posts; unbalanced or empty
//! journals return error without mutating the in-memory ledger.
//! **HARD MODE:** Wipe; rebuild `Ledger::post` all-or-nothing semantics.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Leg {
    pub account: String,
    pub debit: i64,
    pub credit: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PostErr {
    Empty,
    Unbalanced { debits: i64, credits: i64 },
    NegativeAmount,
    BothSides,
    EmptyAccount,
}

#[derive(Debug, Default, Clone)]
pub struct Ledger {
    /// Signed balance per account: debit increases, credit decreases (asset-style).
    balances: BTreeMap<String, i64>,
    posts: usize,
}

impl Ledger {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn balance_of(&self, account: &str) -> i64 {
        *self.balances.get(account).unwrap_or(&0)
    }

    pub fn post_count(&self) -> usize {
        self.posts
    }

    /// Validate then apply every leg, or leave state unchanged.
    pub fn post(&mut self, legs: &[Leg]) -> Result<(), PostErr> {
        validate_legs(legs)?;
        // Snapshot for rollback (simulates atomicity in process memory).
        let snapshot = self.balances.clone();
        let posts_before = self.posts;
        for leg in legs {
            let entry = self.balances.entry(leg.account.clone()).or_insert(0);
            *entry = entry.saturating_add(leg.debit).saturating_sub(leg.credit);
        }
        // Re-check invariant after apply (defense in depth).
        let (d, c) = sum_sides(legs);
        if d != c {
            self.balances = snapshot;
            self.posts = posts_before;
            return Err(PostErr::Unbalanced {
                debits: d,
                credits: c,
            });
        }
        self.posts += 1;
        Ok(())
    }
}

fn sum_sides(legs: &[Leg]) -> (i64, i64) {
    let d: i64 = legs.iter().map(|l| l.debit).sum();
    let c: i64 = legs.iter().map(|l| l.credit).sum();
    (d, c)
}

pub fn validate_legs(legs: &[Leg]) -> Result<(), PostErr> {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn leg(a: &str, d: i64, c: i64) -> Leg {
        Leg {
            account: a.into(),
            debit: d,
            credit: c,
        }
    }

    #[test]
    fn atomic_balanced_post() {
        let mut led = Ledger::new();
        led.post(&[leg("cash", 500, 0), leg("revenue", 0, 500)])
            .unwrap();
        assert_eq!(led.balance_of("cash"), 500);
        assert_eq!(led.balance_of("revenue"), -500);
        assert_eq!(led.post_count(), 1);
    }

    #[test]
    fn unbalanced_leaves_state_untouched() {
        let mut led = Ledger::new();
        led.post(&[leg("cash", 100, 0), leg("revenue", 0, 100)])
            .unwrap();
        let err = led.post(&[leg("cash", 50, 0)]);
        assert!(matches!(err, Err(PostErr::Unbalanced { .. })));
        assert_eq!(led.balance_of("cash"), 100);
        assert_eq!(led.post_count(), 1);
    }

    #[test]
    fn multi_leg_three_way() {
        let mut led = Ledger::new();
        led.post(&[
            leg("cash", 100, 0),
            leg("ar", 50, 0),
            leg("revenue", 0, 150),
        ])
        .unwrap();
        assert_eq!(led.balance_of("cash") + led.balance_of("ar"), 150);
    }
}
