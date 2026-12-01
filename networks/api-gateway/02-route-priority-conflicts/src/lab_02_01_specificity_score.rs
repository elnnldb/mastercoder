//! Lab 02-01 — Route specificity scoring
//!
//! **WHY:** When multiple routes match, more specific wins.
//! **WORKED EXAMPLE:** Score exact > longer prefix > shorter prefix.
//! **HARD MODE:** Wipe; rebuild scoring.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatchKind {
    Exact,
    Prefix,
}

/// Higher score wins. Exact always beats prefix; longer prefix beats shorter.
pub fn specificity(kind: MatchKind, pattern_len: usize) -> u32 {
    match kind {
        MatchKind::Exact => 1_000_000 + pattern_len as u32,
        MatchKind::Prefix => pattern_len as u32,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_beats_prefix() {
        let exact = specificity(MatchKind::Exact, 5);
        let prefix = specificity(MatchKind::Prefix, 100);
        assert!(exact > prefix);
    }

    #[test]
    fn longer_prefix_beats_shorter() {
        assert!(specificity(MatchKind::Prefix, 8) > specificity(MatchKind::Prefix, 3));
    }
}
