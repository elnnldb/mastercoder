//! Lab 08-01 — settlement batch intent summation
//!
//! **WHY:** A settlement batch aggregates captured intents per currency. Sums
//! must be exact in minor units; mixed currencies require separate buckets.
//! **WORKED EXAMPLE:** Two USD intents 100+250 → USD total 350; adding EUR
//! creates a second bucket, does not mix.
//! **HARD MODE:** Wipe; rebuild `BatchSummer::add`.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettleIntent {
    pub id: String,
    pub currency: String,
    pub amount_minor: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SumErr {
    NonPositiveAmount { id: String },
    EmptyCurrency { id: String },
    DuplicateIntent(String),
}

#[derive(Debug, Default, Clone)]
pub struct BatchSummer {
    totals: BTreeMap<String, i64>,
    seen: BTreeMap<String, ()>,
    count: usize,
}

impl BatchSummer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, intent: &SettleIntent) -> Result<(), SumErr> {
        if intent.amount_minor <= 0 {
            return Err(SumErr::NonPositiveAmount {
                id: intent.id.clone(),
            });
        }
        if intent.currency.trim().is_empty() {
            return Err(SumErr::EmptyCurrency {
                id: intent.id.clone(),
            });
        }
        if self.seen.contains_key(&intent.id) {
            return Err(SumErr::DuplicateIntent(intent.id.clone()));
        }
        self.seen.insert(intent.id.clone(), ());
        *self.totals.entry(intent.currency.clone()).or_insert(0) += intent.amount_minor;
        self.count += 1;
        Ok(())
    }

    pub fn total(&self, currency: &str) -> i64 {
        *self.totals.get(currency).unwrap_or(&0)
    }

    pub fn currencies(&self) -> Vec<String> {
        self.totals.keys().cloned().collect()
    }

    pub fn intent_count(&self) -> usize {
        self.count
    }

    pub fn grand_map(&self) -> &BTreeMap<String, i64> {
        &self.totals
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn intent(id: &str, ccy: &str, amt: i64) -> SettleIntent {
        SettleIntent {
            id: id.into(),
            currency: ccy.into(),
            amount_minor: amt,
        }
    }

    #[test]
    fn sums_per_currency() {
        let mut b = BatchSummer::new();
        b.add(&intent("a", "USD", 100)).unwrap();
        b.add(&intent("b", "USD", 250)).unwrap();
        b.add(&intent("c", "EUR", 40)).unwrap();
        assert_eq!(b.total("USD"), 350);
        assert_eq!(b.total("EUR"), 40);
        assert_eq!(b.intent_count(), 3);
        assert_eq!(b.currencies(), vec!["EUR".to_string(), "USD".to_string()]);
    }

    #[test]
    fn rejects_duplicate_and_non_positive() {
        let mut b = BatchSummer::new();
        b.add(&intent("a", "USD", 10)).unwrap();
        assert!(matches!(
            b.add(&intent("a", "USD", 10)),
            Err(SumErr::DuplicateIntent(_))
        ));
        assert!(matches!(
            b.add(&intent("z", "USD", 0)),
            Err(SumErr::NonPositiveAmount { .. })
        ));
    }
}
