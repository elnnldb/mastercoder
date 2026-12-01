//! Lab 07-02 — Host route
//!
//! **WHY:** Ingress first matches Host, then path within that host.
//! **WORKED EXAMPLE:** Host exact match → path prefix backend.
//! **HARD MODE:** Wipe; rebuild host+path router.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathRule {
    pub path: String,
    pub backend: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostRule {
    pub host: String,
    pub paths: Vec<PathRule>,
}

fn path_match(path: &str, rules: &[PathRule]) -> Option<String> {
    let mut best: Option<&PathRule> = None;
    for r in rules {
        let prefix = r.path.trim_end_matches('/');
        let ok = if prefix.is_empty() {
            true
        } else {
            path == prefix || path.starts_with(&format!("{}/", prefix)) || path == r.path
        };
        if ok && best.map(|b| b.path.len()).unwrap_or(0) < r.path.len() {
            best = Some(r);
        }
    }
    best.map(|b| b.backend.clone())
}

pub fn route_host_path(host: &str, path: &str, rules: &[HostRule]) -> Option<String> {
    let host_rule = rules.iter().find(|h| h.host.eq_ignore_ascii_case(host))?;
    path_match(path, &host_rule.paths)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules() -> Vec<HostRule> {
        vec![
            HostRule {
                host: "api.example".into(),
                paths: vec![
                    PathRule { path: "/v1".into(), backend: "api-v1".into() },
                    PathRule { path: "/".into(), backend: "api-root".into() },
                ],
            },
            HostRule {
                host: "www.example".into(),
                paths: vec![PathRule { path: "/".into(), backend: "www".into() }],
            },
        ]
    }

    #[test]
    fn routes_by_host_then_path() {
        assert_eq!(
            route_host_path("api.example", "/v1/x", &rules()).as_deref(),
            Some("api-v1")
        );
        assert_eq!(
            route_host_path("WWW.EXAMPLE", "/", &rules()).as_deref(),
            Some("www")
        );
    }

    #[test]
    fn unknown_host_none() {
        assert!(route_host_path("other", "/", &rules()).is_none());
    }

    #[test]
    fn host_without_path_match_none() {
        let r = vec![HostRule {
            host: "api.example".into(),
            paths: vec![PathRule { path: "/v1".into(), backend: "api-v1".into() }],
        }];
        assert!(route_host_path("api.example", "/v2", &r).is_none());
    }
}
