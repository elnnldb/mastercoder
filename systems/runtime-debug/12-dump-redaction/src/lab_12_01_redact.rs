//! Lab 12-01 — Redact secrets from dump/text reports
//! Failure modes: secret-leak · empty-pattern

pub fn redact(input: &str, secrets: &[&str]) -> Result<String, &'static str> {
    if secrets.iter().any(|s| s.is_empty()) { return Err("empty-pattern"); }
    let mut out = input.to_string();
    for s in secrets {
        let lower = out.to_ascii_lowercase();
        let needle = s.to_ascii_lowercase();
        let mut next = String::new();
        let mut i = 0;
        let bytes = out.as_bytes();
        while i < out.len() {
            if lower[i..].starts_with(&needle) {
                next.push_str("[REDACTED]");
                i += needle.len();
            } else {
                next.push(bytes[i] as char);
                i += 1;
            }
        }
        out = next;
    }
    Ok(out)
}

pub fn assert_clean(s: &str, secrets: &[&str]) -> Result<(), &'static str> {
    let lower = s.to_ascii_lowercase();
    for sec in secrets {
        if !sec.is_empty() && lower.contains(&sec.to_ascii_lowercase()) { return Err("secret-leak"); }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn redacts() {
        let s = redact("token=SECRET99 in core", &["SECRET99"]).unwrap();
        assert!(assert_clean(&s, &["SECRET99"]).is_ok());
        assert_eq!(assert_clean("SECRET99", &["SECRET99"]), Err("secret-leak"));
    }
}
