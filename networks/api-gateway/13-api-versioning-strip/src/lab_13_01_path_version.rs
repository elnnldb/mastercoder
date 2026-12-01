//! Lab 13-01 — Strip path API version
//!
//! **WHY:** Edge sees `/v1/users`; upstream may expect `/users` + version metadata.
//! **WORKED EXAMPLE:** Extract `/vN` prefix and strip.
//! **HARD MODE:** Wipe; rebuild path version stripper.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionedPath {
    pub version: String,
    pub upstream_path: String,
}

pub fn strip_path_version(path: &str) -> Option<VersionedPath> {
    let rest = path.strip_prefix('/')?;
    let mut parts = rest.splitn(2, '/');
    let ver = parts.next()?;
    if !ver.starts_with('v') || ver.len() < 2 || !ver[1..].chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let rem = parts.next().unwrap_or("");
    let upstream = if rem.is_empty() {
        "/".to_string()
    } else {
        format!("/{rem}")
    };
    Some(VersionedPath {
        version: ver.to_string(),
        upstream_path: upstream,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_v1() {
        let v = strip_path_version("/v1/users/42").unwrap();
        assert_eq!(v.version, "v1");
        assert_eq!(v.upstream_path, "/users/42");
    }

    #[test]
    fn rejects_non_version() {
        assert!(strip_path_version("/users").is_none());
    }
}
