//! Lab 12-01 — PII pattern redact (input filter)
//!
//! **WHY:** Strip emails/phones before prompts leave the trust boundary.
//! **WORKED EXAMPLE:** Redact simple email + US-ish phone patterns.
//! **HARD MODE:** Wipe; rebuild redact_pii.
//! **SAFETY:** Defense — protect data; not evasion of filters.

pub fn redact_emails(text: &str) -> String {
    let mut out = String::new();
    for token in text.split_whitespace() {
        let redacted = if token.contains('@') && token.contains('.') {
            "[EMAIL]"
        } else {
            token
        };
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(redacted);
    }
    out
}

pub fn looks_like_phone(token: &str) -> bool {
    let digits: String = token.chars().filter(|c| c.is_ascii_digit()).collect();
    digits.len() >= 10 && digits.len() <= 15
}

pub fn redact_phones(text: &str) -> String {
    let mut out = String::new();
    for token in text.split_whitespace() {
        let redacted = if looks_like_phone(token) {
            "[PHONE]"
        } else {
            token
        };
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(redacted);
    }
    out
}

pub fn redact_pii(text: &str) -> String {
    redact_phones(&redact_emails(text))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_email() {
        let s = redact_pii("contact ada@example.com please");
        assert!(s.contains("[EMAIL]"));
        assert!(!s.contains("ada@example.com"));
    }

    #[test]
    fn redacts_phone() {
        let s = redact_pii("call 555-123-4567 now");
        assert!(s.contains("[PHONE]"));
    }

    #[test]
    fn clean_passthrough() {
        assert_eq!(redact_pii("hello world"), "hello world");
    }
}
