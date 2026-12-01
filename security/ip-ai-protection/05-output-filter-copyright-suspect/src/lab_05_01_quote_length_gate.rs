//! Lab 05-01 — Quote-length gate
//!
//! **WHY:** Long contiguous quotes from third-party works are copyright-suspect.
//! **WORKED EXAMPLE:** Block when longest run of quoted words exceeds max.
//! **HARD MODE:** Wipe; rebuild longest_quoted_run + quote_length_gate.
//! DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuoteGate {
    Pass,
    Block,
}

/// Count words inside the longest `"..."` span (sketch).
pub fn longest_quoted_run(text: &str) -> usize {
    let mut max = 0usize;
    let mut in_q = false;
    let mut cur = String::new();
    for ch in text.chars() {
        if ch == '"' {
            if in_q {
                let words = cur.split_whitespace().filter(|w| !w.is_empty()).count();
                max = max.max(words);
                cur.clear();
            }
            in_q = !in_q;
            continue;
        }
        if in_q {
            cur.push(ch);
        }
    }
    max
}

pub fn quote_length_gate(text: &str, max_words: usize) -> QuoteGate {
    if longest_quoted_run(text) > max_words {
        QuoteGate::Block
    } else {
        QuoteGate::Pass
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_long_quote() {
        let t = r#"He said "one two three four five six" then left."#;
        assert_eq!(quote_length_gate(t, 4), QuoteGate::Block);
    }

    #[test]
    fn passes_short() {
        let t = r#"cite "fair use" briefly"#;
        assert_eq!(quote_length_gate(t, 4), QuoteGate::Pass);
    }
}
