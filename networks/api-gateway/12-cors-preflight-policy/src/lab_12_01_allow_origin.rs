//! Lab 12-01 — CORS allow-origin policy (fail-closed)
//! Failure modes: empty-origin · credentials-with-star · deny

pub fn origin_allowed(origin: &str, allow_list: &[&str], credentials: bool) -> Result<bool, &'static str> {
    if origin.trim().is_empty() { return Err("empty-origin"); }
    if credentials && allow_list.iter().any(|a| *a == "*") {
        return Err("credentials-with-star");
    }
    Ok(allow_list.iter().any(|a| *a == "*" || *a == origin))
}

pub fn reflect_origin(origin: &str, allow_list: &[&str], credentials: bool) -> Result<String, &'static str> {
    if !origin_allowed(origin, allow_list, credentials)? {
        return Err("deny");
    }
    if allow_list.iter().any(|a| *a == "*") && !credentials {
        return Ok("*".into());
    }
    Ok(origin.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn policy() {
        assert_eq!(origin_allowed("https://app.example", &["https://app.example"], false).unwrap(), true);
        assert_eq!(origin_allowed("https://evil", &["https://app.example"], false).unwrap(), false);
        assert_eq!(origin_allowed("https://x", &["*"], true), Err("credentials-with-star"));
        assert_eq!(reflect_origin("https://app.example", &["https://app.example"], true).unwrap(), "https://app.example");
    }
}
