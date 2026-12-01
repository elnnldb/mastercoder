//! Lab 12-02 — Preflight response headers
//!
//! **WHY:** OPTIONS responses advertise allowed methods/headers.
//! **WORKED EXAMPLE:** Build ACAO / ACAM / ACAH header set.
//! **HARD MODE:** Wipe; rebuild preflight header map.

use std::collections::BTreeMap;

pub type Headers = BTreeMap<String, String>;

pub fn preflight_headers(
    allow_origin: &str,
    allow_methods: &[&str],
    allow_headers: &[&str],
) -> Headers {
    let mut h = Headers::new();
    h.insert(
        "access-control-allow-origin".into(),
        allow_origin.to_string(),
    );
    h.insert(
        "access-control-allow-methods".into(),
        allow_methods.join(", "),
    );
    h.insert(
        "access-control-allow-headers".into(),
        allow_headers.join(", "),
    );
    h
}

pub fn is_preflight(method: &str, has_origin: bool, has_request_method: bool) -> bool {
    method.eq_ignore_ascii_case("OPTIONS") && has_origin && has_request_method
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_preflight() {
        let h = preflight_headers("https://app.example", &["GET", "POST"], &["content-type"]);
        assert_eq!(
            h.get("access-control-allow-origin").unwrap(),
            "https://app.example"
        );
        assert!(h.get("access-control-allow-methods").unwrap().contains("POST"));
        assert!(is_preflight("OPTIONS", true, true));
        assert!(!is_preflight("GET", true, true));
    }
}
