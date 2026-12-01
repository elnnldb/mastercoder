//! Lab 08-02 — N-gram corpus hit
//!
//! **WHY:** Near-copy detection uses token n-grams when exact hash misses.
//! **WORKED EXAMPLE:** Whitespace token trigrams; overlap ≥ threshold → hit.
//! **HARD MODE:** Wipe; rebuild trigrams + ngram_overlap.
//! DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.
//! FIDELITY: synthetic n-gram sketch — not a production clone detector.

use std::collections::HashSet;

pub fn tokens(s: &str) -> Vec<&str> {
    s.split_whitespace().filter(|t| !t.is_empty()).collect()
}

pub fn trigrams(toks: &[&str]) -> HashSet<String> {
    let mut set = HashSet::new();
    if toks.len() < 3 {
        return set;
    }
    for w in toks.windows(3) {
        set.insert(format!("{} {} {}", w[0], w[1], w[2]));
    }
    set
}

pub fn ngram_overlap(a: &str, b: &str) -> usize {
    let ta = trigrams(&tokens(a));
    let tb = trigrams(&tokens(b));
    ta.intersection(&tb).count()
}

pub fn ngram_hit(a: &str, corpus: &str, threshold: usize) -> bool {
    ngram_overlap(a, corpus) >= threshold
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_shared_trigram() {
        let corpus = "alpha beta gamma delta";
        let cand = "alpha beta gamma omega";
        assert!(ngram_overlap(cand, corpus) >= 1);
        assert!(ngram_hit(cand, corpus, 1));
        assert!(!ngram_hit("one two", corpus, 1));
    }
}
