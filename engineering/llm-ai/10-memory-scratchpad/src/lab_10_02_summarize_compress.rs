//! Lab 10-02 — Summarize / compress sketch
//!
//! **WHY:** Long histories need compression into a short memory note.
//! **WORKED EXAMPLE:** Fixture summarizer joins first sentences / truncates.
//! **HARD MODE:** Wipe; rebuild compress_turns (mock, no LLM call).

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Turn {
    pub role: String,
    pub content: String,
}

/// Host-testable compress: take first `max_chars` of concatenated roles.
pub fn compress_turns(turns: &[Turn], max_chars: usize) -> String {
    let joined: String = turns
        .iter()
        .map(|t| format!("{}: {}", t.role, t.content))
        .collect::<Vec<_>>()
        .join(" | ");
    if joined.chars().count() <= max_chars {
        return joined;
    }
    joined.chars().take(max_chars).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_passthrough() {
        let turns = vec![Turn {
            role: "user".into(),
            content: "hi".into(),
        }];
        assert_eq!(compress_turns(&turns, 100), "user: hi");
    }

    #[test]
    fn truncates() {
        let turns = vec![Turn {
            role: "user".into(),
            content: "abcdefghij".into(),
        }];
        let s = compress_turns(&turns, 8);
        assert_eq!(s.chars().count(), 8);
    }
}
