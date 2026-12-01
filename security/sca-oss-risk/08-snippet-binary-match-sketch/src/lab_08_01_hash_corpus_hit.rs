//! Lab 08-01 — Hash corpus hit
//!
//! **WHY:** Black Duck–class products match snippets/binaries against a knowledge base.
//! **WORKED EXAMPLE:** FNV-like line hash vs synthetic OSS corpus hashes.
//! **HARD MODE:** Wipe; rebuild hash_line + corpus_hits.
//! DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.
//! FIDELITY: synthetic KB hashes only — not a production binary fingerprint engine.

pub fn hash_line(s: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.trim().as_bytes() {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

pub fn corpus_hits(lines: &[&str], kb: &[u64]) -> usize {
    lines
        .iter()
        .filter(|l| kb.contains(&hash_line(l)))
        .count()
}

pub fn kb_match(hits: usize, threshold: usize) -> bool {
    hits >= threshold
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hits_known_line() {
        let kb = [hash_line("fn known_oss() {}")];
        assert_eq!(corpus_hits(&["fn known_oss() {}", "novel"], &kb), 1);
        assert!(kb_match(1, 1));
        assert!(!kb_match(0, 1));
    }
}
