//! Lab 08-02 — Auth gate before dispatch
//!
//! **WHY:** AuthZ must run before handler side effects.
//! **HARD MODE:** Wipe; rebuild gated_dispatch.

pub fn gated_dispatch(
    authorization: Option<&str>,
    method: &str,
    allowed: &[&str],
) -> Result<(), &'static str> {
    let auth = authorization.ok_or("unauthenticated")?;
    let _token = crate::lab_08_01_bearer_extract::extract_bearer(auth)?;
    if method.is_empty() {
        return Err("bad-method");
    }
    if !allowed.contains(&method) {
        return Err("permission-denied");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_authed_method() {
        assert!(gated_dispatch(Some("Bearer t"), "Get", &["Get", "List"]).is_ok());
    }

    #[test]
    fn denies_missing_and_wrong_method() {
        assert_eq!(gated_dispatch(None, "Get", &["Get"]), Err("unauthenticated"));
        assert_eq!(
            gated_dispatch(Some("Bearer t"), "Delete", &["Get"]),
            Err("permission-denied")
        );
    }
}
