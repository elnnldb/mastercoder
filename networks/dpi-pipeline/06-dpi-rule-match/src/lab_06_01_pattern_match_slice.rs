//! Lab 06-01 — Substring pattern on slice
//!
//! **WHY:** Defensive IDS-like engines match patterns on payload views.
//! **WORKED EXAMPLE:** Needle search on haystack slice.
//! **HARD MODE:** Wipe; rebuild `pattern_matches`.
//! AUTHORIZED LAB ONLY — match concepts, NOT evade.

pub fn pattern_matches(haystack: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() {
        return false;
    }
    haystack.windows(needle.len()).any(|w| w == needle)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_pattern() {
        assert!(pattern_matches(b"abc SELECT id FROM t", b"SELECT"));
        assert!(!pattern_matches(b"hello", b"SELECT"));
        assert!(!pattern_matches(b"abc", b""));
    }
}
