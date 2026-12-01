//! Lab 05-01 — Authorization Bearer presence
//!
//! **WHY:** Gateways fail-closed when Authorization is missing/malformed.
//! **WORKED EXAMPLE:** Extract Bearer token string (structure only).
//! **HARD MODE:** Wipe; rebuild Bearer parser.

pub fn extract_bearer(authorization: Option<&str>) -> Result<&str, &'static str> {
    let h = authorization.ok_or("missing Authorization")?;
    let rest = h
        .strip_prefix("Bearer ")
        .or_else(|| h.strip_prefix("bearer "))
        .ok_or("not Bearer")?;
    if rest.is_empty() || rest.contains(char::is_whitespace) {
        return Err("empty or invalid token");
    }
    Ok(rest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_token() {
        assert_eq!(extract_bearer(Some("Bearer abc.def.ghi")).unwrap(), "abc.def.ghi");
    }

    #[test]
    fn rejects_missing_and_bad() {
        assert!(extract_bearer(None).is_err());
        assert!(extract_bearer(Some("Basic x")).is_err());
        assert!(extract_bearer(Some("Bearer ")).is_err());
    }
}
