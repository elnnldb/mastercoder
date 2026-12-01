//! Lab 07-02 — Absolute-URI forward routing
//!
//! **WHY:** Forward proxies receive absolute-form request-targets.
//! **WORKED EXAMPLE:** Parse absolute URI → origin for routing.
//! **HARD MODE:** Wipe; rebuild `parse_absolute_uri`.
//! DEFENSIVE / AUTHORIZED LAB ONLY.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AbsoluteUri {
    pub scheme: String,
    pub host: String,
    pub port: u16,
    pub path: String,
}

pub fn parse_absolute_uri(uri: &str) -> Option<AbsoluteUri> {
    let (scheme, rest) = uri.split_once("://")?;
    let (authority, path) = match rest.split_once('/') {
        Some((a, p)) => (a, format!("/{p}")),
        None => (rest, "/".to_string()),
    };
    let (host, port) = if let Some((h, p)) = authority.rsplit_once(':') {
        (h.to_string(), p.parse().ok()?)
    } else {
        let default = if scheme.eq_ignore_ascii_case("https") {
            443
        } else {
            80
        };
        (authority.to_string(), default)
    };
    Some(AbsoluteUri {
        scheme: scheme.to_string(),
        host,
        port,
        path,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_http_absolute() {
        let u = parse_absolute_uri("http://api.example.com/v1/items").unwrap();
        assert_eq!(u.scheme, "http");
        assert_eq!(u.host, "api.example.com");
        assert_eq!(u.port, 80);
        assert_eq!(u.path, "/v1/items");
    }

    #[test]
    fn parses_https_with_port() {
        let u = parse_absolute_uri("https://api.example.com:8443/x").unwrap();
        assert_eq!(u.port, 8443);
        assert_eq!(u.path, "/x");
    }
}
