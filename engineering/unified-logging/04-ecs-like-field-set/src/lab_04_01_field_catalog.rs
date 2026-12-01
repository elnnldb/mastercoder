//! Lab 04-01 — Field catalog
//!
//! **WHY:** A shared catalog beats ad-hoc key soup.
//! **WORKED EXAMPLE:** Known set of host/process/url/http fields.
//! **HARD MODE:** Wipe; rebuild catalog helpers.
//! **FIDELITY:** ECS-*like* vocabulary sketch — not wire-compatible ECS.

pub const CATALOG: &[&str] = &[
    "host.name",
    "host.ip",
    "process.pid",
    "process.name",
    "url.path",
    "url.domain",
    "http.request.method",
    "http.response.status_code",
];

pub fn is_cataloged(field: &str) -> bool {
    CATALOG.contains(&field)
}

pub fn catalog_len() -> usize {
    CATALOG.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_host_and_http() {
        assert!(is_cataloged("host.name"));
        assert!(is_cataloged("http.request.method"));
        assert!(is_cataloged("process.pid"));
        assert!(is_cataloged("url.path"));
    }

    #[test]
    fn catalog_nonempty() {
        assert!(catalog_len() >= 8);
    }
}
