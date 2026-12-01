//! Lab 09-01 — mempool fee-per-byte priority queue
//!
//! **WHY:** Miners/validators select transactions by fee density (fee/size).
//! A size-capped mempool must evict the lowest-density txs under pressure.
//! **WORKED EXAMPLE:** Insert txs with densities 10, 2, 5 into cap=2 → keep 10
//! and 5; density-2 is evicted.
//! **HARD MODE:** Wipe; rebuild `Mempool::insert` eviction by fee/byte.
//! DEFENSIVE LAB — simulated mempool only; no network gossip.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MempoolErr {
    ZeroSize,
    EmptyTxId,
    Duplicate(String),
    Overflow,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemTx {
    pub id: String,
    pub fee: u64,
    pub size_bytes: u64,
}

impl MemTx {
    pub fn density(&self) -> Result<u64, MempoolErr> {
        if self.size_bytes == 0 {
            return Err(MempoolErr::ZeroSize);
        }
        Ok(self.fee / self.size_bytes)
    }
}

#[derive(Debug, Clone)]
pub struct Mempool {
    cap: usize,
    txs: Vec<MemTx>,
}

impl Mempool {
    pub fn new(cap: usize) -> Self {
        Self {
            cap: cap.max(1),
            txs: Vec::new(),
        }
    }

    pub fn len(&self) -> usize {
        self.txs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.txs.is_empty()
    }

    pub fn contains(&self, id: &str) -> bool {
        self.txs.iter().any(|t| t.id == id)
    }

    /// Insert by fee density; if over capacity, drop lowest-density first.
    /// Ties: prefer keeping the existing entry (stable under equal density).
    pub fn insert(&mut self, tx: MemTx) -> Result<Option<String>, MempoolErr> {
        if tx.id.trim().is_empty() {
            return Err(MempoolErr::EmptyTxId);
        }
        let _ = tx.density()?;
        if self.contains(&tx.id) {
            return Err(MempoolErr::Duplicate(tx.id));
        }
        self.txs.push(tx);
        let mut evicted = None;
        while self.txs.len() > self.cap {
            let victim = self
                .txs
                .iter()
                .enumerate()
                .min_by_key(|(_, t)| t.density().unwrap_or(0))
                .map(|(i, _)| i)
                .ok_or(MempoolErr::Overflow)?;
            evicted = Some(self.txs.remove(victim).id);
        }
        Ok(evicted)
    }

    pub fn peek_best(&self) -> Option<&MemTx> {
        self.txs.iter().max_by_key(|t| t.density().unwrap_or(0))
    }

    pub fn ordered_ids(&self) -> Vec<String> {
        let mut v: Vec<_> = self.txs.iter().collect();
        v.sort_by_key(|t| std::cmp::Reverse(t.density().unwrap_or(0)));
        v.into_iter().map(|t| t.id.clone()).collect()
    }
}

pub fn fee_density(fee: u64, size_bytes: u64) -> Result<u64, MempoolErr> {
    MemTx {
        id: "_".into(),
        fee,
        size_bytes,
    }
    .density()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tx(id: &str, fee: u64, size: u64) -> MemTx {
        MemTx {
            id: id.into(),
            fee,
            size_bytes: size,
        }
    }

    #[test]
    fn density_and_zero_size() {
        assert_eq!(fee_density(100, 10).unwrap(), 10);
        assert_eq!(fee_density(99, 10).unwrap(), 9);
        assert_eq!(fee_density(5, 0), Err(MempoolErr::ZeroSize));
    }

    #[test]
    fn eviction_keeps_highest_density() {
        let mut mp = Mempool::new(2);
        assert_eq!(mp.insert(tx("a", 100, 10)).unwrap(), None); // dens 10
        assert_eq!(mp.insert(tx("b", 20, 10)).unwrap(), None); // dens 2
        let ev = mp.insert(tx("c", 50, 10)).unwrap(); // dens 5 → evict b
        assert_eq!(ev.as_deref(), Some("b"));
        assert!(mp.contains("a"));
        assert!(mp.contains("c"));
        assert!(!mp.contains("b"));
        assert_eq!(mp.ordered_ids(), vec!["a".to_string(), "c".to_string()]);
        assert_eq!(mp.peek_best().unwrap().id, "a");
    }

    #[test]
    fn duplicate_and_empty_id_fail() {
        let mut mp = Mempool::new(4);
        mp.insert(tx("x", 10, 1)).unwrap();
        assert!(matches!(mp.insert(tx("x", 99, 1)), Err(MempoolErr::Duplicate(_))));
        assert_eq!(mp.insert(tx("  ", 1, 1)), Err(MempoolErr::EmptyTxId));
    }
}
