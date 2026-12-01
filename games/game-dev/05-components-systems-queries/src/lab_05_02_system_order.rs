//! Lab 05-02 — System order
//!
//! **WHY:** Systems must run in a deterministic order (input → sim → present).
//! **WORKED EXAMPLE:** Topological schedule from before/after edges.
//! **HARD MODE:** Wipe; rebuild scheduler.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SystemId {
    Input,
    Physics,
    Animation,
    Render,
}

#[derive(Debug, Clone, Copy)]
pub struct Edge {
    pub before: SystemId,
    pub after: SystemId,
}

pub fn schedule(systems: &[SystemId], edges: &[Edge]) -> Option<Vec<SystemId>> {
    use std::collections::{HashMap, HashSet, VecDeque};
    let set: HashSet<_> = systems.iter().copied().collect();
    let mut indeg: HashMap<SystemId, usize> = systems.iter().map(|s| (*s, 0)).collect();
    let mut adj: HashMap<SystemId, Vec<SystemId>> = HashMap::new();
    for e in edges {
        if !set.contains(&e.before) || !set.contains(&e.after) {
            continue;
        }
        adj.entry(e.before).or_default().push(e.after);
        *indeg.entry(e.after).or_default() += 1;
    }
    let mut zero: Vec<_> = indeg
        .iter()
        .filter(|(_, d)| **d == 0)
        .map(|(s, _)| *s)
        .collect();
    zero.sort_by_key(|s| systems.iter().position(|x| x == s).unwrap_or(0));
    let mut q: VecDeque<_> = zero.into();
    let mut out = Vec::new();
    while let Some(n) = q.pop_front() {
        out.push(n);
        if let Some(nexts) = adj.get(&n) {
            for &m in nexts {
                let d = indeg.get_mut(&m).unwrap();
                *d -= 1;
                if *d == 0 {
                    q.push_back(m);
                }
            }
        }
    }
    if out.len() == systems.len() {
        Some(out)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orders_pipeline() {
        let systems = [
            SystemId::Render,
            SystemId::Input,
            SystemId::Physics,
            SystemId::Animation,
        ];
        let edges = [
            Edge {
                before: SystemId::Input,
                after: SystemId::Physics,
            },
            Edge {
                before: SystemId::Physics,
                after: SystemId::Animation,
            },
            Edge {
                before: SystemId::Animation,
                after: SystemId::Render,
            },
        ];
        let s = schedule(&systems, &edges).unwrap();
        assert_eq!(
            s,
            vec![
                SystemId::Input,
                SystemId::Physics,
                SystemId::Animation,
                SystemId::Render
            ]
        );
    }

    #[test]
    fn detects_cycle() {
        let systems = [SystemId::Input, SystemId::Physics];
        let edges = [
            Edge {
                before: SystemId::Input,
                after: SystemId::Physics,
            },
            Edge {
                before: SystemId::Physics,
                after: SystemId::Input,
            },
        ];
        assert!(schedule(&systems, &edges).is_none());
    }
}
