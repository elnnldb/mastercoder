//! Lab 07-02 — Prefix trie autocomplete
//!
//! **WHY:** Tries turn prefix queries into walks — autocomplete without full scans.
//! **WORKED EXAMPLE:** insert cat/car/dog; prefix 'ca' → car, cat.
//! **HARD MODE:** Wipe; add delete; teach compressed radix trees.

use std::collections::BTreeMap;

#[derive(Default)]
struct TrieNode {
    children: BTreeMap<char, TrieNode>,
    end: bool,
}

#[derive(Default)]
pub struct Trie {
    root: TrieNode,
}

impl Trie {
    pub fn new() -> Self { Self::default() }
    pub fn insert(&mut self, word: &str) {
        let mut node = &mut self.root;
        for ch in word.chars() {
            node = node.children.entry(ch).or_default();
        }
        node.end = true;
    }
    pub fn autocomplete(&self, prefix: &str) -> Vec<String> {
        let mut node = &self.root;
        for ch in prefix.chars() {
            match node.children.get(&ch) {
                Some(n) => node = n,
                None => return vec![],
            }
        }
        let mut out = Vec::new();
        fn dfs(n: &TrieNode, path: &mut String, out: &mut Vec<String>) {
            if n.end {
                out.push(path.clone());
            }
            for (ch, child) in &n.children {
                path.push(*ch);
                dfs(child, path, out);
                path.pop();
            }
        }
        let mut path = prefix.to_string();
        dfs(node, &mut path, &mut out);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn trie() {
        let mut t = Trie::new();
        for w in ["cat", "car", "dog"] {
            t.insert(w);
        }
        assert_eq!(t.autocomplete("ca"), vec!["car".to_string(), "cat".to_string()]);
        assert!(t.autocomplete("z").is_empty());
    }
}
