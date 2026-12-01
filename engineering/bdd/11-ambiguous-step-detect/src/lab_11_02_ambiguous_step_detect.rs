//! Lab 11-02 — Pattern overlap score
//!
//! **WHY:** High overlap suggests ambiguity risk.
//! **WORKED EXAMPLE:** Multi-case fail-closed gates.
//! **HARD MODE:** Wipe; rebuild from tests only.
//! Host façade — defensive only; no live network/browser automation.


pub fn overlap_score(a: &str, b: &str) -> usize {
    a.bytes().zip(b.bytes()).take_while(|(x, y)| x == y).count()
}

pub fn risky_overlap(a: &str, b: &str, threshold: usize) -> bool {
    overlap_score(a, b) >= threshold && a != b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scores() {
        assert_eq!(overlap_score("user logs", "user logout"), 8);
        assert!(risky_overlap("^user", "^user logs", 4));
    }

    #[test]
    fn identical_not_risky() {
        assert!(!risky_overlap("x", "x", 1));
    }
}
