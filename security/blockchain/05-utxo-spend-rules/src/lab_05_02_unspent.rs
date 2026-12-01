//! Lab 05-02 — outpoint map, spend marking, double-spend reject
//!
//! **WHY:** Each outpoint is spendable once. A second spend of the same
//! (txid, vout) is a double-spend and must fail closed.
//! **WORKED EXAMPLE:** insert outpoint → spend Ok → spend again DoubleSpend.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct OutPoint {
    pub txid: String,
    pub vout: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Utxo {
    pub value: u64,
    pub spent: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UtxoErr {
    AlreadyExists,
    NotFound,
    AlreadySpent,
    DoubleSpend,
    EmptyTxid,
}

#[derive(Debug, Default, Clone)]
pub struct UtxoSet {
    map: HashMap<OutPoint, Utxo>,
}

impl UtxoSet {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, op: OutPoint, value: u64) -> Result<(), UtxoErr> {
        if op.txid.is_empty() {
            return Err(UtxoErr::EmptyTxid);
        }
        if self.map.contains_key(&op) {
            return Err(UtxoErr::AlreadyExists);
        }
        self.map.insert(op, Utxo { value, spent: false });
        Ok(())
    }

    pub fn get(&self, op: &OutPoint) -> Result<&Utxo, UtxoErr> {
        self.map.get(op).ok_or(UtxoErr::NotFound)
    }

    pub fn is_unspent(&self, op: &OutPoint) -> Result<bool, UtxoErr> {
        Ok(!self.get(op)?.spent)
    }

    /// Mark outpoint spent; reject if missing or already spent.
    pub fn spend(&mut self, op: &OutPoint) -> Result<u64, UtxoErr> {
        let utxo = self.map.get_mut(op).ok_or(UtxoErr::NotFound)?;
        if utxo.spent {
            return Err(UtxoErr::DoubleSpend);
        }
        utxo.spent = true;
        Ok(utxo.value)
    }

    pub fn unspent_count(&self) -> usize {
        self.map.values().filter(|u| !u.spent).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn op(txid: &str, vout: u32) -> OutPoint {
        OutPoint {
            txid: txid.into(),
            vout,
        }
    }

    #[test]
    fn insert_spend_success() {
        let mut set = UtxoSet::new();
        set.insert(op("txA", 0), 50).unwrap();
        set.insert(op("txA", 1), 25).unwrap();
        assert!(set.is_unspent(&op("txA", 0)).unwrap());
        assert_eq!(set.spend(&op("txA", 0)).unwrap(), 50);
        assert!(!set.is_unspent(&op("txA", 0)).unwrap());
        assert_eq!(set.unspent_count(), 1);
    }

    #[test]
    fn double_spend_and_missing() {
        let mut set = UtxoSet::new();
        set.insert(op("txB", 0), 10).unwrap();
        set.spend(&op("txB", 0)).unwrap();
        assert_eq!(set.spend(&op("txB", 0)), Err(UtxoErr::DoubleSpend));
        assert_eq!(set.spend(&op("missing", 0)), Err(UtxoErr::NotFound));
        assert_eq!(
            set.insert(op("txB", 0), 1),
            Err(UtxoErr::AlreadyExists)
        );
        assert_eq!(set.insert(op("", 0), 1), Err(UtxoErr::EmptyTxid));
        assert_eq!(set.get(&op("nope", 0)), Err(UtxoErr::NotFound));
    }
}
