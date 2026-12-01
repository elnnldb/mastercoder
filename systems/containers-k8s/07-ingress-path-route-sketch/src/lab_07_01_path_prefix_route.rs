//! Lab 07-01 — Path prefix route
//!
//! **WHY:** Ingress path rules match longest prefix (sketch) onto a backend.
//! **WORKED EXAMPLE:** Choose most specific matching path prefix.
//! **HARD MODE:** Wipe; rebuild path router.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathRule {
    pub path: String,
    pub backend: String,
}

pub fn match_path_prefix(path: &str, rules: &[PathRule]) -> Option<String> {
    let mut best: Option<&PathRule> = None;
    for r in rules {
        if path == r.path || path.starts_with(&format!("{}", r.path.trim_end_matches('/'))) {
            // normalize: prefix match — "/api" matches "/api" and "/api/x"
            let prefix = r.path.trim_end_matches('/');
            let ok = if prefix.is_empty() {
                path.starts_with('/')
            } else {
                path == prefix
                    || path.starts_with(&format!("{}/", prefix))
                    || path == r.path
            };
            if ok {
                if best.map(|b| b.path.len()).unwrap_or(0) < r.path.len() {
                    best = Some(r);
                }
            }
        }
    }
    best.map(|b| b.backend.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn longest_prefix_wins() {
        let rules = vec![
            PathRule { path: "/".into(), backend: "root".into() },
            PathRule { path: "/api".into(), backend: "api".into() },
            PathRule { path: "/api/v2".into(), backend: "api-v2".into() },
        ];
        assert_eq!(match_path_prefix("/api/v2/users", &rules).as_deref(), Some("api-v2"));
        assert_eq!(match_path_prefix("/api/x", &rules).as_deref(), Some("api"));
        assert_eq!(match_path_prefix("/other", &rules).as_deref(), Some("root"));
    }

    #[test]
    fn none_when_no_match() {
        let rules = vec![PathRule { path: "/api".into(), backend: "api".into() }];
        assert!(match_path_prefix("/health", &rules).is_none());
    }

    #[test]
    fn exact_path_matches() {
        let rules = vec![PathRule { path: "/healthz".into(), backend: "health".into() }];
        assert_eq!(match_path_prefix("/healthz", &rules).as_deref(), Some("health"));
    }
}
