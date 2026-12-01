//! Lab 03-02 — Depth classify
//!
//! **WHY:** Policy often treats direct and transitive deps differently.
//! **WORKED EXAMPLE:** BFS depth from root; depth 1 = Direct, >1 = Transitive.
//! **HARD MODE:** Wipe; rebuild DepthClass + classify_depth.
//! DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.

use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DepthClass {
    Root,
    Direct,
    Transitive,
    Unreachable,
}

pub fn bfs_depth(edges: &[(&str, &str)], root: &str, target: &str) -> Option<usize> {
    if root == target {
        return Some(0);
    }
    let mut adj: HashMap<&str, Vec<&str>> = HashMap::new();
    for (p, c) in edges {
        adj.entry(*p).or_default().push(*c);
    }
    let mut q = VecDeque::from([(root, 0usize)]);
    let mut seen = HashSet::from([root]);
    while let Some((n, d)) = q.pop_front() {
        if let Some(kids) = adj.get(n) {
            for &k in kids {
                if seen.insert(k) {
                    if k == target {
                        return Some(d + 1);
                    }
                    q.push_back((k, d + 1));
                }
            }
        }
    }
    None
}

pub fn classify_depth(depth: Option<usize>) -> DepthClass {
    match depth {
        Some(0) => DepthClass::Root,
        Some(1) => DepthClass::Direct,
        Some(d) if d > 1 => DepthClass::Transitive,
        _ => DepthClass::Unreachable,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_direct_and_transitive() {
        let edges = [("root", "a"), ("a", "b")];
        assert_eq!(classify_depth(bfs_depth(&edges, "root", "a")), DepthClass::Direct);
        assert_eq!(
            classify_depth(bfs_depth(&edges, "root", "b")),
            DepthClass::Transitive
        );
        assert_eq!(
            classify_depth(bfs_depth(&edges, "root", "z")),
            DepthClass::Unreachable
        );
    }
}
