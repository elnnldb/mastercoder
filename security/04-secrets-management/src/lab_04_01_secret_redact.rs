//! Lab 04-01 — Secret redaction
//!
//! **WHY:** Secrets in logs are incidents. Redact before emit.
//! **WORKED EXAMPLE:** Authorization: Bearer ***REDACTED***
//! **HARD MODE:** Rebuild patterns; never log raw tokens.
//! DEFENSIVE ONLY.

fn replace_after_prefix(text: &str, prefixes: &[&str]) -> String {
    let lower = text.to_ascii_lowercase();
    for pref in prefixes {
        if let Some(idx) = lower.find(pref) {
            let val_start = idx + pref.len();
            let rest = &text[val_start..];
            let val_len = rest.find(|c: char| c.is_whitespace()).unwrap_or(rest.len());
            if val_len == 0 {
                continue;
            }
            let mut out = String::with_capacity(text.len());
            out.push_str(&text[..val_start]);
            out.push_str("***REDACTED***");
            out.push_str(&text[val_start + val_len..]);
            return out;
        }
    }
    text.to_string()
}

pub fn redact(text: &str) -> String {
    let mut out = text.to_string();
    // Authorization: Bearer TOKEN
    {
        let lower = out.to_ascii_lowercase();
        if let Some(idx) = lower.find("authorization:") {
            let after = &out[idx..];
            let lower_after = after.to_ascii_lowercase();
            if let Some(b) = lower_after.find("bearer ") {
                let val_start = idx + b + "bearer ".len();
                let rest = &out[val_start..];
                let val_len = rest.find(char::is_whitespace).unwrap_or(rest.len());
                if val_len > 0 {
                    let mut next = String::new();
                    next.push_str(&out[..val_start]);
                    next.push_str("***REDACTED***");
                    next.push_str(&out[val_start + val_len..]);
                    out = next;
                }
            }
        }
    }
    out = replace_after_prefix(&out, &["api_key=", "api_key:", "api-key=", "api-key:"]);
    out = replace_after_prefix(&out, &["password=", "password:"]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bearer() {
        let r = redact("Authorization: Bearer supersecret");
        assert!(r.contains("***REDACTED***"));
        assert!(!r.contains("supersecret"));
    }

    #[test]
    fn api_key_and_password() {
        let r = redact("api_key=leak password=also");
        assert!(!r.contains("leak"));
        assert!(!r.contains("also"));
    }
}
