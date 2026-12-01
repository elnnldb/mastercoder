//! Lab 08-01 — Host header → upstream map
//!
//! **WHY:** Reverse proxies route by Host to a backend.
//! **WORKED EXAMPLE:** Lookup upstream from Host.
//! **HARD MODE:** Wipe; rebuild `resolve_upstream`.
//! DEFENSIVE / AUTHORIZED LAB ONLY.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Upstream {
    pub address: String,
    pub port: u16,
}

#[derive(Debug, Clone)]
pub struct HostMap {
    pub routes: Vec<(String, Upstream)>,
}

pub fn resolve_upstream<'a>(map: &'a HostMap, host: &str) -> Option<&'a Upstream> {
    map.routes
        .iter()
        .find(|(h, _)| h.eq_ignore_ascii_case(host))
        .map(|(_, u)| u)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_host() {
        let map = HostMap {
            routes: vec![
                (
                    "www.example.com".into(),
                    Upstream {
                        address: "10.0.0.10".into(),
                        port: 8080,
                    },
                ),
                (
                    "api.example.com".into(),
                    Upstream {
                        address: "10.0.0.11".into(),
                        port: 8081,
                    },
                ),
            ],
        };
        let u = resolve_upstream(&map, "API.example.com").unwrap();
        assert_eq!(u.address, "10.0.0.11");
        assert_eq!(u.port, 8081);
        assert!(resolve_upstream(&map, "other").is_none());
    }
}
