//! Lab 06-02 — Cookie flag review (fixture Set-Cookie)
//!
//! **WHY:** Session cookies on fixtures should show Secure, HttpOnly, SameSite.
//! **WORKED EXAMPLE:** parse a Set-Cookie line; report missing flags.
//! **HARD MODE:** Wipe; rebuild cookie flag checker.
//! AUTHORIZED ASSESSMENT ONLY — You only assess systems you own or have written authorization for.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CookieReview {
    pub name: String,
    pub missing_flags: Vec<&'static str>,
}

pub fn review_set_cookie(line: &str) -> CookieReview {
    let lower = line.to_lowercase();
    let name = line
        .split('=')
        .next()
        .unwrap_or("unknown")
        .trim()
        .to_string();
    let mut missing = Vec::new();
    if !lower.contains("secure") {
        missing.push("Secure");
    }
    if !lower.contains("httponly") {
        missing.push("HttpOnly");
    }
    if !lower.contains("samesite") {
        missing.push("SameSite");
    }
    CookieReview {
        name,
        missing_flags: missing,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weak_session_cookie() {
        let r = review_set_cookie("session=abc; Path=/");
        assert_eq!(r.name, "session");
        assert_eq!(r.missing_flags, vec!["Secure", "HttpOnly", "SameSite"]);
    }

    #[test]
    fn hardened_session_cookie() {
        let r = review_set_cookie("session=abc; Path=/; Secure; HttpOnly; SameSite=Lax");
        assert!(r.missing_flags.is_empty());
    }
}
