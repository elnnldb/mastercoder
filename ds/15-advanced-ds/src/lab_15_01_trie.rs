//! Lab 15-01 — Trie (ASCII lowercase)
//!
//! **Why this matters:** Tries compress prefix relationships for autocomplete, spell check,
//! and multi-pattern string search.
//!
//! **Worked example:** insert `"apple"`, prefix `"app"` matches before full word insert completes search path.
//!
//! **Complexity:** insert/search `O(L)` for word length L; space proportional to stored chars.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

#[derive(Default)]
pub struct Trie {
    children: [Option<Box<Trie>>; 26],
    end: bool,
}

impl Trie {
    pub fn new() -> Self {
        Self::default()
    }

    fn idx(b: u8) -> usize {
        (b - b'a') as usize
    }

    pub fn insert(&mut self, word: &str) {
        let mut node = self;
        for b in word.bytes() {
            let i = Self::idx(b);
            if node.children[i].is_none() {
                node.children[i] = Some(Box::new(Trie::default()));
            }
            node = node.children[i].as_mut().unwrap();
        }
        node.end = true;
    }

    pub fn search(&self, word: &str) -> bool {
        Self::walk(self, word, true)
    }

    pub fn starts_with(&self, prefix: &str) -> bool {
        Self::walk(self, prefix, false)
    }

    fn walk(node: &Trie, s: &str, need_end: bool) -> bool {
        let mut node = node;
        for b in s.bytes() {
            let i = Self::idx(b);
            let Some(next) = node.children[i].as_ref() else {
                return false;
            };
            node = next;
        }
        !need_end || node.end
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trie() {
        let mut t = Trie::new();
        t.insert("apple");
        assert!(t.search("apple"));
        assert!(!t.search("app"));
        assert!(t.starts_with("app"));
        t.insert("app");
        assert!(t.search("app"));
    }
}