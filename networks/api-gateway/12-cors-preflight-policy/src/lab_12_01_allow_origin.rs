//! Lab 12-01 — CORS allow-origin check
//!
//! **WHY:** Preflight must validate Origin against an allow-list (fail-closed).
//! **WORKED EXAMPLE:** Exact origin match or `*`.
//! **HARD MODE:** Wipe; rebuild origin policy.

pub fn origin_allowed(origin: &str, allow_list: &[&str]) -> bool {
    allow_list.iter().any(|a| *a == "*" || *a == origin)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allow_list_and_star() {
        assert!(origin_allowed("https://app.example", &["https://app.example"]));
        assert!(!origin_allowed("https://evil.example", &["https://app.example"]));
        assert!(origin_allowed("https://any", &["*"]));
    }
}
