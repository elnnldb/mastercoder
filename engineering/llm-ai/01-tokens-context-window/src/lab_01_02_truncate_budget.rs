//! Lab 01-02 — Truncate with budget
//!
//! **WHY:** Context windows are finite; keep a reserve for the completion.
//! **WORKED EXAMPLE:** Truncate input so estimate + reserve ≤ budget.
//! **HARD MODE:** Wipe; rebuild truncate_to_budget.

pub fn estimate_tokens(text: &str) -> usize {
    let chars = text.chars().count();
    if chars == 0 {
        0
    } else {
        chars.div_ceil(4)
    }
}

/// Keep a prefix whose estimate leaves `reserve` tokens for the completion.
pub fn truncate_to_budget(text: &str, budget: usize, reserve: usize) -> String {
    let allow = budget.saturating_sub(reserve);
    if allow == 0 {
        return String::new();
    }
    if estimate_tokens(text) <= allow {
        return text.to_string();
    }
    // Binary-search character prefix by estimate.
    let chars: Vec<char> = text.chars().collect();
    let mut lo = 0usize;
    let mut hi = chars.len();
    while lo < hi {
        let mid = (lo + hi + 1) / 2;
        let candidate: String = chars[..mid].iter().collect();
        if estimate_tokens(&candidate) <= allow {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    chars[..lo].iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn within_budget_unchanged() {
        let s = "hello";
        assert_eq!(truncate_to_budget(s, 100, 10), s);
    }

    #[test]
    fn reserve_zeroes_when_budget_tight() {
        assert_eq!(truncate_to_budget("abcdefghij", 5, 5), "");
    }

    #[test]
    fn truncates_long_input() {
        let long = "a".repeat(400); // ~100 tokens
        let out = truncate_to_budget(&long, 50, 10); // allow 40
        assert!(estimate_tokens(&out) <= 40);
        assert!(out.len() < long.len());
    }
}
