//! Lab 01-01 — Token count estimate
//!
//! **WHY:** Budgets and truncation need a host-testable token estimate
//! (not a full BPE vocab download).
//! **WORKED EXAMPLE:** Whitespace / ~4-char heuristic counter.
//! **HARD MODE:** Wipe; rebuild estimate helpers.

/// Rough estimate: max(1, ceil(chars/4)) for non-empty; whitespace words as alt.
pub fn estimate_tokens_chars(text: &str) -> usize {
    let chars = text.chars().count();
    if chars == 0 {
        return 0;
    }
    chars.div_ceil(4)
}

pub fn estimate_tokens_words(text: &str) -> usize {
    text.split_whitespace().count()
}

pub fn estimate_tokens(text: &str) -> usize {
    // Blend: take the max of char and word heuristics (conservative for budgets).
    estimate_tokens_chars(text).max(estimate_tokens_words(text))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_is_zero() {
        assert_eq!(estimate_tokens(""), 0);
        assert_eq!(estimate_tokens_chars(""), 0);
    }

    #[test]
    fn short_string() {
        assert_eq!(estimate_tokens_chars("abcd"), 1);
        assert_eq!(estimate_tokens_chars("abcde"), 2);
        assert_eq!(estimate_tokens_words("one two three"), 3);
    }

    #[test]
    fn blended_conservative() {
        let t = "hi";
        assert_eq!(estimate_tokens(t), estimate_tokens_chars(t).max(estimate_tokens_words(t)));
    }
}
