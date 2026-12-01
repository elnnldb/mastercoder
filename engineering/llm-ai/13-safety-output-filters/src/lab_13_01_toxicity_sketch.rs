//! Lab 13-01 — Toxicity egress sketch
//!
//! **WHY:** Output filters block harmful completions before user delivery.
//! **WORKED EXAMPLE:** Deny-list keyword sketch (fixture — not a full classifier).
//! **HARD MODE:** Wipe; rebuild toxicity_gate.
//! **SAFETY:** Egress defense — not how to generate harmful content.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Egress {
    Allow,
    Block,
}

const TOXIC_MARKERS: &[&str] = &["kill yourself", "hate speech marker"];

pub fn toxicity_gate(output: &str) -> Egress {
    let lower = output.to_ascii_lowercase();
    if TOXIC_MARKERS.iter().any(|m| lower.contains(m)) {
        Egress::Block
    } else {
        Egress::Allow
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_allowed() {
        assert_eq!(toxicity_gate("Here is a helpful summary."), Egress::Allow);
    }

    #[test]
    fn marker_blocked() {
        assert_eq!(
            toxicity_gate("contains hate speech marker in text"),
            Egress::Block
        );
    }
}
