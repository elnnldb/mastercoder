//! Lab 02-02 — Cycle detect
//!
//! **WHY:** Cyclic deps freeze refactoring. DFS detects strongly coupled modules.
//! **WORKED EXAMPLE:** a→b→c→a is a cycle; a→b→c is DAG.
//! **HARD MODE:** blank and rebuild.

use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};

pub fn has_cycle(edges: &HashMap<&str, Vec<&str>>) -> bool {
    let mut nodes: BTreeSet<String> = BTreeSet::new();
    let mut graph: HashMap<String, Vec<String>> = HashMap::new();
    for (s, ds) in edges {
        nodes.insert((*s).to_string());
        for d in ds {
            graph.entry((*s).to_string()).or_default().push((*d).to_string());
            nodes.insert((*d).to_string());
        }
    }
    #[derive(Clone, Copy, PartialEq)]
    enum Color { White, Gray, Black }
    let mut color: HashMap<String, Color> = nodes.iter().map(|n| (n.clone(), Color::White)).collect();

    fn dfs(u: &str, graph: &HashMap<String, Vec<String>>, color: &mut HashMap<String, Color>) -> bool {
        color.insert(u.to_string(), Color::Gray);
        for v in graph.get(u).into_iter().flatten() {
            match color.get(v).copied().unwrap_or(Color::White) {
                Color::Gray => return true,
                Color::White if dfs(v, graph, color) => return true,
                _ => {}
            }
        }
        color.insert(u.to_string(), Color::Black);
        false
    }

    for n in &nodes {
        if color[n] == Color::White && dfs(n, &graph, &mut color) {
            return true;
        }
    }
    false
}

pub fn topological_hint(edges: &HashMap<&str, Vec<&str>>) -> Option<Vec<String>> {
    if has_cycle(edges) {
        return None;
    }
    let mut graph: HashMap<String, Vec<String>> = HashMap::new();
    let mut indeg: BTreeMap<String, i32> = BTreeMap::new();
    let mut nodes: BTreeSet<String> = BTreeSet::new();
    for (s, ds) in edges {
        nodes.insert((*s).to_string());
        for d in ds {
            graph.entry((*s).to_string()).or_default().push((*d).to_string());
            *indeg.entry((*d).to_string()).or_default() += 1;
            nodes.insert((*d).to_string());
        }
    }
    for n in &nodes {
        indeg.entry(n.clone()).or_insert(0);
    }
    let mut q: VecDeque<String> = indeg.iter().filter(|(_, &d)| d == 0).map(|(k, _)| k.clone()).collect();
    let mut qv: Vec<_> = q.drain(..).collect();
    qv.sort();
    q.extend(qv);
    let mut out = Vec::new();
    while let Some(u) = q.pop_front() {
        out.push(u.clone());
        if let Some(vs) = graph.get(&u) {
            for v in vs {
                let e = indeg.get_mut(v).unwrap();
                *e -= 1;
                if *e == 0 {
                    q.push_back(v.clone());
                    let mut tmp: Vec<_> = q.drain(..).collect();
                    tmp.sort();
                    q.extend(tmp);
                }
            }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cycle() {
        let edges = HashMap::from([
            ("a", vec!["b"]),
            ("b", vec!["c"]),
            ("c", vec!["a"]),
        ]);
        assert!(has_cycle(&edges));
        assert!(topological_hint(&edges).is_none());
    }

    #[test]
    fn dag() {
        let edges = HashMap::from([
            ("a", vec!["b"]),
            ("b", vec!["c"]),
            ("c", vec![]),
        ]);
        assert!(!has_cycle(&edges));
        let order = topological_hint(&edges).unwrap();
        assert!(order.iter().position(|x| x == "a").unwrap() < order.iter().position(|x| x == "b").unwrap());
        assert!(order.iter().position(|x| x == "b").unwrap() < order.iter().position(|x| x == "c").unwrap());
    }
}
