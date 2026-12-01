//! Lab 08-01 — Bearer token from RPC metadata
//!
//! **WHY:** Handlers must not see unauthenticated calls.
//! **HARD MODE:** Wipe; rebuild extract_bearer.

pub fn extract_bearer(authorization: &str) -> Result<&str, &'static str> {
    let rest = authorization
        .strip_prefix("Bearer ")
        .or_else(|| authorization.strip_prefix("bearer "))
        .ok_or("not-bearer")?;
    if rest.is_empty() {
        return Err("empty-token");
    }
    if rest.chars().any(|c| c.is_whitespace()) {
        return Err("malformed");
    }
    Ok(rest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts() {
        assert_eq!(extract_bearer("Bearer abc.def"), Ok("abc.def"));
    }

    #[test]
    fn fail_closed() {
        assert_eq!(extract_bearer("Basic x"), Err("not-bearer"));
        assert_eq!(extract_bearer("Bearer "), Err("empty-token"));
        assert_eq!(extract_bearer("Bearer a b"), Err("malformed"));
    }
}
