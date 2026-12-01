//! Lab 07-02 — Cycle detect
//!
//! **WHY:** A cycle in the wait-for graph means deadlock.
//! **WORKED EXAMPLE:** DFS cycle detection over adjacency list.
//! **HARD MODE:** Wipe; rebuild has_cycle.

use std::collections::{HashMap, HashSet};

pub type TxId = u32;

pub fn has_cycle(edges: &HashMap<TxId, Vec<TxId>>) -> bool {
    let mut visited = HashSet::new();
    let mut stack = HashSet::new();

    fn dfs(
        n: TxId,
        edges: &HashMap<TxId, Vec<TxId>>,
        visited: &mut HashSet<TxId>,
        stack: &mut HashSet<TxId>,
    ) -> bool {
        if !visited.insert(n) {
            return false;
        }
        stack.insert(n);
        if let Some(nbrs) = edges.get(&n) {
            for &m in nbrs {
                if stack.contains(&m) {
                    return true;
                }
                if dfs(m, edges, visited, stack) {
                    return true;
                }
            }
        }
        stack.remove(&n);
        false
    }

    for &n in edges.keys() {
        if !visited.contains(&n) && dfs(n, edges, &mut visited, &mut stack) {
            return true;
        }
    }
    // also start from nodes that only appear as targets
    let mut nodes: HashSet<TxId> = edges.keys().copied().collect();
    for vs in edges.values() {
        nodes.extend(vs.iter().copied());
    }
    for n in nodes {
        if !visited.contains(&n) && dfs(n, edges, &mut visited, &mut stack) {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_cycle() {
        let mut e = HashMap::new();
        e.insert(1, vec![2]);
        e.insert(2, vec![3]);
        assert!(!has_cycle(&e));
    }

    #[test]
    fn simple_cycle() {
        let mut e = HashMap::new();
        e.insert(1, vec![2]);
        e.insert(2, vec![1]);
        assert!(has_cycle(&e));
    }

    #[test]
    fn longer_cycle() {
        let mut e = HashMap::new();
        e.insert(1, vec![2]);
        e.insert(2, vec![3]);
        e.insert(3, vec![1]);
        assert!(has_cycle(&e));
    }

    #[test]
    fn empty_graph() {
        assert!(!has_cycle(&HashMap::new()));
    }
}
