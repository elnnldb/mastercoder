//! Lab 05-02 — Known-phrase gate
//!
//! **WHY:** Famous protected phrases need an allow/deny list before egress.
//! **WORKED EXAMPLE:** Case-insensitive contains against known-phrase corpus.
//! **HARD MODE:** Wipe; rebuild known_phrase_gate.
//! DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhraseGate {
    Pass,
    Block,
}

pub fn known_phrase_gate(text: &str, known: &[&str]) -> PhraseGate {
    let lower = text.to_lowercase();
    for p in known {
        if !p.is_empty() && lower.contains(&p.to_lowercase()) {
            return PhraseGate::Block;
        }
    }
    PhraseGate::Pass
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_known() {
        assert_eq!(
            known_phrase_gate("sing Hakuna Matata loudly", &["hakuna matata"]),
            PhraseGate::Block
        );
    }

    #[test]
    fn passes_clean() {
        assert_eq!(
            known_phrase_gate("original prose here", &["hakuna matata"]),
            PhraseGate::Pass
        );
    }
}
