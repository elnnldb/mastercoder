//! Lab 08-01 — Pattern redact
//!
//! **WHY:** Emails and card-like tokens must not leave the process.
//! **WORKED EXAMPLE:** Redact email-like tokens to [REDACTED].
//! **HARD MODE:** Wipe; rebuild redact_pii.
//! **FIDELITY:** Heuristic pattern sketch — not a full DLP engine.
//! **SAFETY:** Defense — redact before emit; never teach secret exfil.

pub fn looks_like_email(tok: &str) -> bool {
    let bytes = tok.as_bytes();
    if let Some(at) = bytes.iter().position(|&b| b == b'@') {
        at > 0 && bytes[at + 1..].contains(&b'.') && !tok.ends_with('.')
    } else {
        false
    }
}

pub fn redact_pii(text: &str) -> String {
    text.split_whitespace()
        .map(|t| if looks_like_email(t) { "[REDACTED]" } else { t })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_email() {
        let out = redact_pii("user ada@example.com ok");
        assert!(out.contains("[REDACTED]"));
        assert!(!out.contains("ada@"));
        assert!(out.contains("user"));
        assert!(out.contains("ok"));
    }

    #[test]
    fn leaves_normal_words() {
        assert_eq!(redact_pii("hello world"), "hello world");
    }
}
