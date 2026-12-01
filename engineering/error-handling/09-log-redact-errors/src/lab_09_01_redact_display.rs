//! Lab 09-01 — Redact secrets from error Display
//!
//! **WHY:** Tokens in logs become credential leaks in centralized logging.
//! **WORKED EXAMPLE:** Scrub patterns before formatting public/log strings.
//! **HARD MODE:** Multiple patterns; empty pattern rejected.
//!
//! Failure modes: secret-leak · empty-pattern · partial-mask-miss

pub fn redact(input: &str, secrets: &[&str]) -> Result<String, &'static str> {
    if secrets.iter().any(|s| s.is_empty()) {
        return Err("empty-pattern");
    }
    let mut out = input.to_string();
    for s in secrets {
        let mut next = String::with_capacity(out.len());
        let lower = out.to_ascii_lowercase();
        let needle = s.to_ascii_lowercase();
        let mut i = 0;
        while i < out.len() {
            if lower[i..].starts_with(&needle) {
                next.push_str("[REDACTED]");
                i += needle.len();
            } else {
                next.push(out.as_bytes()[i] as char);
                i += 1;
            }
        }
        out = next;
    }
    Ok(out)
}

pub fn assert_no_secrets(display: &str, secrets: &[&str]) -> Result<(), &'static str> {
    let lower = display.to_ascii_lowercase();
    for s in secrets {
        if !s.is_empty() && lower.contains(&s.to_ascii_lowercase()) {
            return Err("secret-leak");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_token() {
        let s = redact("auth failed token=ABC123zz", &["ABC123zz"]).unwrap();
        assert!(assert_no_secrets(&s, &["ABC123zz"]).is_ok());
        assert!(s.contains("[REDACTED]"));
    }

    #[test]
    fn detects_leak() {
        assert_eq!(
            assert_no_secrets("x sk_live_1 y", &["sk_live_1"]),
            Err("secret-leak")
        );
    }

    #[test]
    fn empty_pattern_closed() {
        assert_eq!(redact("a", &[""]), Err("empty-pattern"));
    }
}
