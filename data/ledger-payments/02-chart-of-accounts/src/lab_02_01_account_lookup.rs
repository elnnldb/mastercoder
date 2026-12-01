//! Lab 02-01 — chart of accounts lookup with typed accounts
//!
//! **WHY:** Posts must resolve against a known chart. Unknown codes must be
//! rejected; account *type* (asset/liability/equity/revenue/expense) drives
//! normal balance and reporting.
//! **WORKED EXAMPLE:** Register 1000=Asset, 2000=Liability; lookup 1000 ok;
//! lookup 9999 → UnknownAccount.
//! **HARD MODE:** Wipe; rebuild `ChartOfAccounts::resolve`.

use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccountType {
    Asset,
    Liability,
    Equity,
    Revenue,
    Expense,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    pub code: String,
    pub name: String,
    pub acct_type: AccountType,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChartErr {
    UnknownAccount(String),
    DuplicateCode(String),
    EmptyCode,
}

#[derive(Debug, Default, Clone)]
pub struct ChartOfAccounts {
    by_code: BTreeMap<String, Account>,
}

impl ChartOfAccounts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, account: Account) -> Result<(), ChartErr> {
        if account.code.trim().is_empty() {
            return Err(ChartErr::EmptyCode);
        }
        if self.by_code.contains_key(&account.code) {
            return Err(ChartErr::DuplicateCode(account.code));
        }
        self.by_code.insert(account.code.clone(), account);
        Ok(())
    }

    pub fn resolve(&self, code: &str) -> Result<&Account, ChartErr> {
        self.by_code
            .get(code)
            .ok_or_else(|| ChartErr::UnknownAccount(code.to_string()))
    }

    pub fn require_type(&self, code: &str, expected: AccountType) -> Result<&Account, ChartErr> {
        let acct = self.resolve(code)?;
        if acct.acct_type != expected {
            // reuse Unknown as "not the expected role" is too soft; still Err path
            return Err(ChartErr::UnknownAccount(format!(
                "{} (type mismatch)",
                code
            )));
        }
        Ok(acct)
    }

    pub fn len(&self) -> usize {
        self.by_code.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_code.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn acct(code: &str, name: &str, t: AccountType) -> Account {
        Account {
            code: code.into(),
            name: name.into(),
            acct_type: t,
        }
    }

    #[test]
    fn lookup_known_types() {
        let mut chart = ChartOfAccounts::new();
        chart
            .register(acct("1000", "Cash", AccountType::Asset))
            .unwrap();
        chart
            .register(acct("2000", "AP", AccountType::Liability))
            .unwrap();
        chart
            .register(acct("3000", "Equity", AccountType::Equity))
            .unwrap();
        chart
            .register(acct("4000", "Sales", AccountType::Revenue))
            .unwrap();
        chart
            .register(acct("5000", "Rent", AccountType::Expense))
            .unwrap();
        assert_eq!(
            chart.resolve("1000").unwrap().acct_type,
            AccountType::Asset
        );
        assert_eq!(
            chart.resolve("5000").unwrap().acct_type,
            AccountType::Expense
        );
        assert_eq!(chart.len(), 5);
    }

    #[test]
    fn rejects_unknown_and_duplicate() {
        let mut chart = ChartOfAccounts::new();
        chart
            .register(acct("1000", "Cash", AccountType::Asset))
            .unwrap();
        assert!(matches!(
            chart.resolve("9999"),
            Err(ChartErr::UnknownAccount(_))
        ));
        assert!(matches!(
            chart.register(acct("1000", "Dup", AccountType::Asset)),
            Err(ChartErr::DuplicateCode(_))
        ));
    }
}
