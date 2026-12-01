//! Lab 13-02 — Header version → upstream rewrite
//!
//! **WHY:** Some APIs version via `Accept` / `X-API-Version` instead of path.
//! **WORKED EXAMPLE:** Read version header and rewrite upstream path prefix.
//! **HARD MODE:** Wipe; rebuild header-driven rewrite.

pub fn rewrite_with_header_version(path: &str, version: Option<&str>) -> Result<String, &'static str> {
    let v = version.ok_or("missing api version")?;
    if !v.starts_with('v') || !v[1..].chars().all(|c| c.is_ascii_digit()) {
        return Err("bad version");
    }
    let path = if path.starts_with('/') { path.to_string() } else { format!("/{path}") };
    Ok(format!("/{v}{path}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rewrites_path() {
        assert_eq!(
            rewrite_with_header_version("/orders", Some("v2")).unwrap(),
            "/v2/orders"
        );
        assert!(rewrite_with_header_version("/orders", None).is_err());
        assert!(rewrite_with_header_version("/orders", Some("two")).is_err());
    }
}
