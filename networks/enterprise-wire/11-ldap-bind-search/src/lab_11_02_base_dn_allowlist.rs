//! Lab 11-02 — LDAP search base DN + size/time limits
//!
//! **WHY:** Unrestricted base DN or unlimited sizeLimit DoS directories.
//! **WORKED EXAMPLE:** Prefix allowlist + size/time caps.
//! **HARD MODE:** Wipe; rebuild `base_dn_allowed` / `search_ok`.
//! DEFENSIVE / host façade only.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    Base,
    OneLevel,
    Subtree,
}

pub fn normalize_dn(dn: &str) -> String {
    dn.trim().to_ascii_lowercase()
}

pub fn base_dn_allowed(base: &str, allow: &[&str]) -> bool {
    let b = normalize_dn(base);
    allow.iter().any(|a| {
        let a = normalize_dn(a);
        b == a || b.ends_with(&format!(",{a}"))
    })
}

pub fn parse_scope(s: &str) -> Option<Scope> {
    match s {
        "base" => Some(Scope::Base),
        "one" => Some(Scope::OneLevel),
        "sub" => Some(Scope::Subtree),
        _ => None,
    }
}

pub fn search_ok(
    base: &str,
    allow: &[&str],
    scope: Scope,
    size_limit: u32,
    time_limit: u32,
    max_size: u32,
    max_time: u32,
) -> Result<(), &'static str> {
    let _ = scope;
    if !base_dn_allowed(base, allow) {
        return Err("base-denied");
    }
    if size_limit == 0 || size_limit > max_size {
        return Err("size");
    }
    if time_limit == 0 || time_limit > max_time {
        return Err("time");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_and_child() {
        assert!(base_dn_allowed(
            "ou=users,dc=example,dc=com",
            &["dc=example,dc=com"]
        ));
        assert!(base_dn_allowed("dc=example,dc=com", &["dc=example,dc=com"]));
    }

    #[test]
    fn deny_foreign() {
        assert!(!base_dn_allowed("dc=evil,dc=com", &["dc=example,dc=com"]));
    }

    #[test]
    fn search_limits() {
        let allow = ["dc=example,dc=com"];
        assert!(search_ok(
            "ou=u,dc=example,dc=com",
            &allow,
            Scope::Subtree,
            100,
            30,
            1000,
            60
        )
        .is_ok());
        assert_eq!(
            search_ok("dc=evil,dc=com", &allow, Scope::Base, 10, 10, 100, 60),
            Err("base-denied")
        );
        assert_eq!(
            search_ok(
                "dc=example,dc=com",
                &allow,
                Scope::Base,
                0,
                10,
                100,
                60
            ),
            Err("size")
        );
        assert_eq!(parse_scope("sub"), Some(Scope::Subtree));
        assert!(parse_scope("nope").is_none());
    }
}
