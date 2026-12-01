//! Lab 13-02 — RESTCONF path allowlist (RFC 8040)
//!
//! **WHY:** Path traversal via `..` or alternate roots escapes YANG mounts.
//! **WORKED EXAMPLE:** Only `/restconf/data/...` prefixes allowed.
//! **HARD MODE:** Wipe; rebuild `restconf_path_allowed`.
//! DEFENSIVE / AUTHORIZED LAB ONLY.

pub fn restconf_path_allowed(path: &str, roots: &[&str]) -> bool {
    if path.contains("..") {
        return false;
    }
    roots.iter().any(|r| path.starts_with(r))
}

pub fn admit_restconf_method(method: &str, path: &str, roots: &[&str]) -> Result<(), &'static str> {
    let methods = ["GET", "HEAD", "OPTIONS", "POST", "PUT", "PATCH", "DELETE"];
    if !methods.contains(&method) {
        return Err("bad-method");
    }
    if !restconf_path_allowed(path, roots) {
        return Err("deny-path");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ok_path() {
        assert!(restconf_path_allowed("/restconf/data/ietf-interfaces:interfaces", &["/restconf/data"]));
    }

    #[test]
    fn traversal_denied() {
        assert!(!restconf_path_allowed("/restconf/data/../secrets", &["/restconf/data"]));
    }
}
