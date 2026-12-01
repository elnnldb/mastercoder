//! Lab 03-02 — N-gram overlap sketch
//!
//! **WHY:** Near-copy detection needs fuzzy features beyond exact hashes.
//! **WORKED EXAMPLE:** Word trigrams + Jaccard-like overlap vs synthetic bag.
//! **HARD MODE:** Wipe; rebuild ngrams + jaccard_overlap.
//! DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.
//! FIDELITY: teaching sketch on synthetic tokens only.

pub fn ngrams(text: &str, n: usize) -> Vec<String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    if n == 0 || words.len() < n {
        return Vec::new();
    }
    words
        .windows(n)
        .map(|w| w.join(" "))
        .collect()
}

pub fn jaccard_overlap(a: &[String], b: &[String]) -> f64 {
    if a.is_empty() && b.is_empty() {
        return 1.0;
    }
    let mut inter = 0usize;
    for x in a {
        if b.contains(x) {
            inter += 1;
        }
    }
    let union = a.len() + b.len() - inter;
    if union == 0 {
        0.0
    } else {
        inter as f64 / union as f64
    }
}

pub fn above_threshold(score: f64, threshold: f64) -> bool {
    score >= threshold
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trigrams_and_jaccard() {
        let a = ngrams("the quick brown fox", 3);
        let b = ngrams("the quick brown dog", 3);
        assert_eq!(a.len(), 2);
        let s = jaccard_overlap(&a, &b);
        assert!(s > 0.0 && s < 1.0);
        assert!(above_threshold(1.0, 0.9));
    }

    #[test]
    fn short_text_empty() {
        assert!(ngrams("one two", 3).is_empty());
    }
}
