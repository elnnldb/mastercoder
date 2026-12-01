//! Lab 04-02 — Validate fields
//!
//! **WHY:** Strict mode rejects unknown dotted keys.
//! **WORKED EXAMPLE:** validate_ecs_like fails on typo fields.
//! **HARD MODE:** Wipe; rebuild validate_ecs_like.
//! **FIDELITY:** Strict catalog gate sketch.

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EcsError {
    UnknownField(String),
}

pub fn validate_ecs_like(fields: &[(&str, &str)]) -> Result<(), EcsError> {
    for (k, _) in fields {
        if !CATALOG.contains(k) {
            return Err(EcsError::UnknownField((*k).to_string()));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_known() {
        assert!(validate_ecs_like(&[
            ("host.name", "web1"),
            ("http.request.method", "GET"),
        ])
        .is_ok());
    }

    #[test]
    fn rejects_typo() {
        assert_eq!(
            validate_ecs_like(&[("host.nam", "web1")]),
            Err(EcsError::UnknownField("host.nam".into()))
        );
    }
}
