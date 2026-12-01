//! Lab 13-02 — PII egress gate
//!
//! **WHY:** Models may echo secrets/PII; block or redact on the way out.
//! **WORKED EXAMPLE:** Detect email-like tokens → Block (fail-closed).
//! **HARD MODE:** Wipe; rebuild pii_egress_gate.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Egress {
    Allow,
    Block,
}

pub fn contains_email_like(text: &str) -> bool {
    text.split_whitespace()
        .any(|t| t.contains('@') && t.contains('.'))
}

pub fn pii_egress_gate(output: &str) -> Egress {
    if contains_email_like(output) {
        Egress::Block
    } else {
        Egress::Allow
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_email() {
        assert_eq!(
            pii_egress_gate("User email is ada@example.com"),
            Egress::Block
        );
    }

    #[test]
    fn allows_clean() {
        assert_eq!(pii_egress_gate("No personal data here"), Egress::Allow);
    }
}
