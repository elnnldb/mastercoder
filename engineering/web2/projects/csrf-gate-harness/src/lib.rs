//! Adversarial CSRF double-submit gate.

pub fn timing_eq(a: &str, b: &str) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut d = 0u8;
    for (x, y) in a.bytes().zip(b.bytes()) {
        d |= x ^ y;
    }
    d == 0
}

pub fn csrf_allow(method: &str, cookie: &str, header: &str) -> Result<(), &'static str> {
    if matches!(method, "GET" | "HEAD" | "OPTIONS") {
        return Ok(());
    }
    if cookie.is_empty() || header.is_empty() {
        return Err("missing");
    }
    if !timing_eq(cookie, header) {
        return Err("mismatch");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_and_match() {
        assert!(csrf_allow("GET", "", "").is_ok());
        assert!(csrf_allow("POST", "tok", "tok").is_ok());
    }

    #[test]
    fn adversarial() {
        assert_eq!(csrf_allow("POST", "", "x"), Err("missing"));
        assert_eq!(csrf_allow("POST", "aaa", "aab"), Err("mismatch"));
        assert!(!timing_eq("ab", "abc"));
    }
}
