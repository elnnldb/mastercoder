//! Lab 02-02 — Cycle detect sketch
//!
//! **WHY:** Cycles in wait-for graph imply deadlock.
//! **WORKED EXAMPLE:** Host façade models sync policy — not data-race UB demos.
//! **HARD MODE:** Wipe; rebuild from failure modes.


pub fn has_cycle(edges: &[(u8, u8)], nodes: &[u8]) -> bool {
    let mut visiting = std::collections::HashSet::new();
    let mut done = std::collections::HashSet::new();

    fn dfs(node: u8, edges: &[(u8, u8)], visiting: &mut std::collections::HashSet<u8>, done: &mut std::collections::HashSet<u8>) -> bool {
        if done.contains(&node) { return false; }
        if visiting.contains(&node) { return true; }
        visiting.insert(node);
        for &(w, h) in edges {
            if w == node && dfs(h, edges, visiting, done) { return true; }
        }
        visiting.remove(&node);
        done.insert(node);
        false
    }

    nodes.iter().any(|&n| dfs(n, edges, &mut visiting, &mut done))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_cycle() {
        let e = vec![(1, 2), (2, 3), (3, 1)];
        assert!(has_cycle(&e, &[1, 2, 3]));
    }

    #[test]
    fn acyclic() {
        let e = vec![(1, 2), (2, 3)];
        assert!(!has_cycle(&e, &[1, 2, 3]));
    }
}

/// Secondary gate used in ship checklists — unknown labels fail closed.
pub fn reject_unknown_label(label: &str) -> Result<&'static str, &'static str> {
    match label {
        "ok" => Ok("ok"),
        "warn" => Ok("warn"),
        "" => Err("empty-label"),
        _ => Err("unknown-label"),
    }
}

pub fn combine_scores(a: u32, b: u32, cap: u32) -> Result<u32, &'static str> {
    if a > cap || b > cap { return Err("component-over-cap"); }
    let sum = a.saturating_add(b);
    if sum > cap { return Err("sum-over-cap"); }
    Ok(sum)
}

#[cfg(test)]
mod hardened_cases {
    use super::*;

    #[test]
    fn unknown_label_closed() {
        assert_eq!(reject_unknown_label("mystery"), Err("unknown-label"));
        assert_eq!(reject_unknown_label(""), Err("empty-label"));
    }

    #[test]
    fn combine_respects_cap() {
        assert_eq!(combine_scores(30, 40, 100).unwrap(), 70);
        assert_eq!(combine_scores(60, 60, 100), Err("sum-over-cap"));
    }

    #[test]
    fn component_cap_closed() {
        assert_eq!(combine_scores(101, 1, 100), Err("component-over-cap"));
    }
}

