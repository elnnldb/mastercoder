//! Lab 07-01 — Wait-for edge
//!
//! **WHY:** Lock waits create directed edges TxWaiter → TxHolder.
//! **WORKED EXAMPLE:** Record and query wait-for edges.
//! **HARD MODE:** Wipe; rebuild WaitForGraph::add / waiters_of.

use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TxId(pub u32);

#[derive(Debug, Default)]
pub struct WaitForGraph {
    /// edge waiter -> holders waited upon
    edges: HashMap<TxId, HashSet<TxId>>,
}

impl WaitForGraph {
    pub fn add_edge(&mut self, waiter: TxId, holder: TxId) {
        self.edges.entry(waiter).or_default().insert(holder);
    }

    pub fn remove_waiter(&mut self, waiter: TxId) {
        self.edges.remove(&waiter);
    }

    pub fn holders_for(&self, waiter: TxId) -> Vec<TxId> {
        self.edges
            .get(&waiter)
            .map(|s| {
                let mut v: Vec<_> = s.iter().copied().collect();
                v.sort_by_key(|t| t.0);
                v
            })
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_edge() {
        let mut g = WaitForGraph::default();
        g.add_edge(TxId(1), TxId(2));
        assert_eq!(g.holders_for(TxId(1)), vec![TxId(2)]);
    }

    #[test]
    fn multiple_holders() {
        let mut g = WaitForGraph::default();
        g.add_edge(TxId(1), TxId(3));
        g.add_edge(TxId(1), TxId(2));
        assert_eq!(g.holders_for(TxId(1)), vec![TxId(2), TxId(3)]);
    }

    #[test]
    fn remove_clears() {
        let mut g = WaitForGraph::default();
        g.add_edge(TxId(1), TxId(2));
        g.remove_waiter(TxId(1));
        assert!(g.holders_for(TxId(1)).is_empty());
    }
}
