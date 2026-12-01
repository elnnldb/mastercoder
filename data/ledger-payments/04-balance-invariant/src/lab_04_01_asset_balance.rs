//! Lab 04-01 — per-account running balance
//!
//! **WHY:** After each post, every account must reflect a consistent running
//! balance. Drift between stored balances and replayed legs is a silent ledger
//! corruption signal.
//! **WORKED EXAMPLE:** Debit cash 100, credit revenue 100 → cash=100,
//! revenue=-100. Second post debit expense 40 / credit cash 40 → cash=60.
//! **HARD MODE:** Wipe; rebuild `RunningBalances::apply`.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BalanceMove {
    pub account: String,
    pub debit: i64,
    pub credit: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BalErr {
    UnbalancedPost,
    NegativeAmount,
    UnknownAccount(String),
    BothSides,
}

#[derive(Debug, Default, Clone)]
pub struct RunningBalances {
    bal: BTreeMap<String, i64>,
    known: bool,
}

impl RunningBalances {
    pub fn new() -> Self {
        Self::default()
    }

    /// Open accounts that are allowed to receive moves.
    pub fn open_accounts<I, S>(&mut self, codes: I)
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        for c in codes {
            self.bal.entry(c.into()).or_insert(0);
        }
        self.known = true;
    }

    pub fn get(&self, account: &str) -> i64 {
        *self.bal.get(account).unwrap_or(&0)
    }

    pub fn apply(&mut self, moves: &[BalanceMove]) -> Result<(), BalErr> {
        let mut d: i64 = 0;
        let mut c: i64 = 0;
        for m in moves {
            if m.debit < 0 || m.credit < 0 {
                return Err(BalErr::NegativeAmount);
            }
            if m.debit > 0 && m.credit > 0 {
                return Err(BalErr::BothSides);
            }
            if self.known && !self.bal.contains_key(&m.account) {
                return Err(BalErr::UnknownAccount(m.account.clone()));
            }
            d += m.debit;
            c += m.credit;
        }
        if d != c {
            return Err(BalErr::UnbalancedPost);
        }
        for m in moves {
            let e = self.bal.entry(m.account.clone()).or_insert(0);
            *e = e.saturating_add(m.debit).saturating_sub(m.credit);
        }
        Ok(())
    }

    pub fn snapshot(&self) -> BTreeMap<String, i64> {
        self.bal.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mv(a: &str, d: i64, c: i64) -> BalanceMove {
        BalanceMove {
            account: a.into(),
            debit: d,
            credit: c,
        }
    }

    #[test]
    fn running_balance_updates() {
        let mut rb = RunningBalances::new();
        rb.open_accounts(["cash", "revenue", "expense"]);
        rb.apply(&[mv("cash", 100, 0), mv("revenue", 0, 100)])
            .unwrap();
        assert_eq!(rb.get("cash"), 100);
        assert_eq!(rb.get("revenue"), -100);
        rb.apply(&[mv("expense", 40, 0), mv("cash", 0, 40)])
            .unwrap();
        assert_eq!(rb.get("cash"), 60);
        assert_eq!(rb.get("expense"), 40);
    }

    #[test]
    fn rejects_unbalanced_and_unknown() {
        let mut rb = RunningBalances::new();
        rb.open_accounts(["cash", "revenue"]);
        assert!(matches!(
            rb.apply(&[mv("cash", 10, 0)]),
            Err(BalErr::UnbalancedPost)
        ));
        assert!(matches!(
            rb.apply(&[mv("ghost", 5, 0), mv("revenue", 0, 5)]),
            Err(BalErr::UnknownAccount(_))
        ));
        assert_eq!(rb.get("cash"), 0);
    }
}
