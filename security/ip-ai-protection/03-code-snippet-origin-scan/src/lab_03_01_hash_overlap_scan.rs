//! Lab 03-01 — Hash overlap vs corpus
//!
//! **WHY:** Exact chunk reuse against a known corpus is a first-pass origin signal.
//! **WORKED EXAMPLE:** FNV-like hash of normalized lines vs synthetic corpus set.
//! **HARD MODE:** Wipe; rebuild hash_line + overlap_hits.
//! DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.
//! FIDELITY: synthetic corpus hashes only — not a production plagiarism engine.

pub fn hash_line(s: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.trim().as_bytes() {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

pub fn overlap_hits(candidate_lines: &[&str], corpus_hashes: &[u64]) -> usize {
    candidate_lines
        .iter()
        .filter(|l| {
            let h = hash_line(l);
            corpus_hashes.contains(&h)
        })
        .count()
}

pub fn suspect(hits: usize, threshold: usize) -> bool {
    hits >= threshold
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_exact_line() {
        let corpus = [hash_line("fn secret() {}")];
        assert_eq!(overlap_hits(&["fn secret() {}", "ok"], &corpus), 1);
        assert!(suspect(1, 1));
    }

    #[test]
    fn misses_novel() {
        let corpus = [hash_line("alpha")];
        assert_eq!(overlap_hits(&["beta"], &corpus), 0);
        assert!(!suspect(0, 1));
    }
}
