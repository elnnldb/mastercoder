//! Lab 07-01 — Inverted index
//!
//! **WHY:** Search is pointers from terms to docs — not scanning every document.
//! **WORKED EXAMPLE:** index two docs; query 'cat' → doc ids.
//! **HARD MODE:** Wipe; add AND query intersection; teach posting lists.

use std::collections::{HashMap, HashSet};

pub struct InvertedIndex {
    postings: HashMap<String, HashSet<String>>,
}

impl Default for InvertedIndex {
    fn default() -> Self { Self::new() }
}

impl InvertedIndex {
    pub fn new() -> Self { Self { postings: HashMap::new() } }
    pub fn add(&mut self, doc_id: &str, text: &str) {
        for term in text.to_lowercase().split_whitespace() {
            self.postings.entry(term.to_string()).or_default().insert(doc_id.to_string());
        }
    }
    pub fn search(&self, term: &str) -> HashSet<String> {
        self.postings.get(&term.to_lowercase()).cloned().unwrap_or_default()
    }
    pub fn search_and(&self, terms: &[&str]) -> HashSet<String> {
        if terms.is_empty() {
            return HashSet::new();
        }
        let mut out = self.search(terms[0]);
        for t in &terms[1..] {
            out = out.intersection(&self.search(t)).cloned().collect();
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inverted() {
        let mut idx = InvertedIndex::new();
        idx.add("1", "cat sat");
        idx.add("2", "cat dog");
        assert_eq!(idx.search("cat"), HashSet::from(["1".into(), "2".into()]));
        assert_eq!(idx.search_and(&["cat", "dog"]), HashSet::from(["2".into()]));
    }
}
