//! Adversarial error-policy gates.

pub fn contains_secret(display: &str, secrets: &[&str]) -> bool {
    let lower = display.to_ascii_lowercase();
    secrets.iter().any(|s| !s.is_empty() && lower.contains(&s.to_ascii_lowercase()))
}

pub fn sanitize(display: &str, secrets: &[&str]) -> String {
    let mut out = display.to_string();
    for s in secrets {
        if s.is_empty() {
            continue;
        }
        // case-insensitive replace via simple scan
        let mut result = String::with_capacity(out.len());
        let hay = out.to_ascii_lowercase();
        let needle = s.to_ascii_lowercase();
        let mut i = 0;
        let bytes = out.as_bytes();
        while i < out.len() {
            if hay[i..].starts_with(&needle) {
                result.push_str("[REDACTED]");
                i += needle.len();
            } else {
                result.push(bytes[i] as char);
                i += 1;
            }
        }
        out = result;
    }
    out
}

pub fn retry_allowed(attempt: u32, max_attempts: u32, retryable: bool) -> bool {
    retryable && attempt < max_attempts && max_attempts > 0
}

pub fn has_source_chain(depth: usize) -> bool {
    depth >= 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secret_leak_detected() {
        assert!(contains_secret("auth failed token=abcSECRET99", &["abcSECRET99"]));
        assert!(!contains_secret("auth failed", &["abcSECRET99"]));
    }

    #[test]
    fn sanitize_redacts() {
        let s = sanitize("bearer sk_live_DEADBEEF expired", &["sk_live_DEADBEEF"]);
        assert!(!contains_secret(&s, &["sk_live_DEADBEEF"]));
        assert!(s.contains("[REDACTED]"));
    }

    #[test]
    fn unbounded_retry_closed() {
        assert!(!retry_allowed(3, 3, true));
        assert!(!retry_allowed(0, 3, false));
        assert!(retry_allowed(0, 3, true));
        assert!(!retry_allowed(0, 0, true));
    }

    #[test]
    fn missing_source_closed() {
        assert!(!has_source_chain(1));
        assert!(has_source_chain(2));
    }
}
