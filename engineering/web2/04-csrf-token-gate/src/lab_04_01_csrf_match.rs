//! Lab 04-01 — CSRF double-submit gate (timing-safe compare façade)
//! Failure modes: missing-token · mismatch · unsafe-method-skip-fail

pub fn is_safe_method(m: &str) -> bool {
    matches!(m, "GET" | "HEAD" | "OPTIONS" | "TRACE")
}

pub fn timing_eq(a: &str, b: &str) -> bool {
    if a.len() != b.len() { return false; }
    let mut diff = 0u8;
    for (x, y) in a.bytes().zip(b.bytes()) { diff |= x ^ y; }
    diff == 0
}

pub fn csrf_check(method: &str, cookie: &str, header: &str) -> Result<(), &'static str> {
    if is_safe_method(method) { return Ok(()); }
    if cookie.is_empty() || header.is_empty() { return Err("missing-token"); }
    if !timing_eq(cookie, header) { return Err("mismatch"); }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn safe_skip_and_match() {
        assert!(csrf_check("GET", "", "").is_ok());
        assert!(csrf_check("POST", "abc", "abc").is_ok());
    }
    #[test]
    fn fails() {
        assert_eq!(csrf_check("POST", "", "x"), Err("missing-token"));
        assert_eq!(csrf_check("POST", "abc", "abd"), Err("mismatch"));
        assert!(!timing_eq("ab", "abc"));
    }
}
