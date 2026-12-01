//! Lab 03-01 — OpenAPI endpoint enumeration (fixture)
//!
//! **WHY:** Inventory endpoints from YOUR provided OpenAPI fixture — not live scanners.
//! **WORKED EXAMPLE:** parse minimal `METHOD /path` lines into Endpoint records.
//! **HARD MODE:** Wipe; rebuild parser from fixture format.
//! AUTHORIZED ASSESSMENT ONLY — You only assess systems you own or have written authorization for.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Endpoint {
    pub method: String,
    pub path: String,
}

/// Minimal fixture format (one per line): `METHOD /path`
pub const OPENAPI_FIXTURE: &str = "\
GET /health
GET /users
POST /users
GET /users/{id}
PUT /users/{id}/role
DELETE /sessions/{id}
";

pub fn enumerate_endpoints(fixture: &str) -> Vec<Endpoint> {
    fixture
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter_map(|line| {
            let mut parts = line.split_whitespace();
            let method = parts.next()?.to_uppercase();
            let path = parts.next()?.to_string();
            Some(Endpoint { method, path })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_fixture() {
        let eps = enumerate_endpoints(OPENAPI_FIXTURE);
        assert_eq!(eps.len(), 6);
        assert_eq!(
            eps[0],
            Endpoint {
                method: "GET".into(),
                path: "/health".into()
            }
        );
        assert!(eps
            .iter()
            .any(|e| e.method == "DELETE" && e.path == "/sessions/{id}"));
    }

    #[test]
    fn ignores_blank_and_comments() {
        let f = "# comment\n\nGET /x\n";
        assert_eq!(enumerate_endpoints(f).len(), 1);
    }
}
