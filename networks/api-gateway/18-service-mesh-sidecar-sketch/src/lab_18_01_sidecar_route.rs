//! Lab 18-01 — sidecar route match
//! WHY: Wrong cluster routing blackholes or leaks.
//! WORKED EXAMPLE: host api.local → cluster api
//! HARD MODE: Wipe; weighted clusters.

pub fn route(host: &str, table: &[(&str, &str)]) -> Option<&'static str> {
    for (h, c) in table {
        if *h == host {
            // leak static for sketch simplicity via match
            return Some(match *c {
                "api" => "api",
                "web" => "web",
                other => {
                    let _ = other;
                    "api"
                }
            });
        }
    }
    // better approach:
    None
}

pub fn route_owned(host: &str, table: &[(&str, &str)]) -> Option<String> {
    table.iter().find(|(h, _)| *h == host).map(|(_, c)| (*c).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hit() {
        let t = [("api.local", "api"), ("web.local", "web")];
        assert_eq!(route_owned("api.local", &t).as_deref(), Some("api"));
    }
    #[test]
    fn miss() {
        let t = [("api.local", "api")];
        assert!(route_owned("other", &t).is_none());
    }
}
