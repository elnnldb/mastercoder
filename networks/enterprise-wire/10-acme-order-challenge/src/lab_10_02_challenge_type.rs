//! Lab 10-02 — ACME challenge type allowlist
//!
//! **WHY:** Wildcard or `tls-alpn-01` may be disabled by policy.
//! **WORKED EXAMPLE:** Accept only `http-01` / `dns-01` when configured.
//! **HARD MODE:** Wipe; rebuild `challenge_allowed`.

pub fn challenge_allowed(typ: &str, allow: &[&str]) -> bool {
    allow.iter().any(|a| *a == typ)
}

pub fn pick_challenge(types: &[&str], allow: &[&str]) -> Option<&'static str> {
    for t in types {
        if challenge_allowed(t, allow) {
            return Some(match *t {
                "http-01" => "http-01",
                "dns-01" => "dns-01",
                "tls-alpn-01" => "tls-alpn-01",
                _ => return None,
            });
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_http() {
        assert_eq!(
            pick_challenge(&["dns-01", "http-01"], &["http-01"]),
            Some("http-01")
        );
    }

    #[test]
    fn deny_all() {
        assert!(pick_challenge(&["tls-alpn-01"], &["http-01"]).is_none());
    }
}
