//! Lab 01-01 — Path prefix and exact match
//!
//! **WHY:** Gateways route by path; exact and prefix rules differ.
//! **WORKED EXAMPLE:** Exact vs prefix matcher.
//! **HARD MODE:** Wipe; rebuild path matching.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathRule<'a> {
    Exact(&'a str),
    Prefix(&'a str),
}

pub fn path_matches(rule: PathRule<'_>, path: &str) -> bool {
    match rule {
        PathRule::Exact(p) => path == p,
        PathRule::Prefix(p) => {
            if p == "/" {
                return path.starts_with('/');
            }
            path == p
                || path.starts_with(&format!("{p}/"))
                || (p.ends_with('/') && path.starts_with(p))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_only_full_path() {
        assert!(path_matches(PathRule::Exact("/v1/users"), "/v1/users"));
        assert!(!path_matches(PathRule::Exact("/v1/users"), "/v1/users/1"));
    }

    #[test]
    fn prefix_allows_children() {
        assert!(path_matches(PathRule::Prefix("/v1"), "/v1"));
        assert!(path_matches(PathRule::Prefix("/v1"), "/v1/users"));
        assert!(!path_matches(PathRule::Prefix("/v1"), "/v2/users"));
    }
}
