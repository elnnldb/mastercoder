//! Lab 05-01 — CORS preflight allowlists
//! Failure modes: wildcard-with-credentials · method-deny · header-deny

#[derive(Debug, Clone)]
pub struct CorsPolicy {
    pub origins: Vec<String>,
    pub methods: Vec<String>,
    pub headers: Vec<String>,
    pub credentials: bool,
    pub max_age: u32,
}

pub fn preflight(p: &CorsPolicy, origin: &str, method: &str, req_headers: &[&str]) -> Result<u32, &'static str> {
    if origin.is_empty() { return Err("empty-origin"); }
    if p.credentials && p.origins.iter().any(|o| o == "*") { return Err("wildcard-with-credentials"); }
    if !p.origins.iter().any(|o| o == "*" || o == origin) { return Err("origin-deny"); }
    if !p.methods.iter().any(|m| m.eq_ignore_ascii_case(method)) { return Err("method-deny"); }
    for h in req_headers {
        if !p.headers.iter().any(|a| a.eq_ignore_ascii_case(h)) { return Err("header-deny"); }
    }
    Ok(p.max_age.min(86400))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn pol() -> CorsPolicy {
        CorsPolicy { origins: vec!["https://app.example".into()], methods: vec!["POST".into(),"GET".into()], headers: vec!["content-type".into()], credentials: true, max_age: 999999 }
    }
    #[test]
    fn ok_clamped() {
        assert_eq!(preflight(&pol(), "https://app.example", "POST", &["Content-Type"]).unwrap(), 86400);
    }
    #[test]
    fn denies() {
        let mut p = pol();
        p.origins = vec!["*".into()];
        assert_eq!(preflight(&p, "https://x", "POST", &[]), Err("wildcard-with-credentials"));
        assert_eq!(preflight(&pol(), "https://evil", "POST", &[]), Err("origin-deny"));
        assert_eq!(preflight(&pol(), "https://app.example", "PUT", &[]), Err("method-deny"));
    }
}
