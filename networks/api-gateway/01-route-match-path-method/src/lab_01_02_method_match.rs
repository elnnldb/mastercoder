//! Lab 01-02 — HTTP method match
//!
//! **WHY:** Same path may allow GET but not DELETE (RFC 9110 methods).
//! **WORKED EXAMPLE:** Method allow-list on a route.
//! **HARD MODE:** Wipe; rebuild method gate.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Method {
    Get,
    Post,
    Put,
    Patch,
    Delete,
    Options,
    Head,
}

pub fn parse_method(s: &str) -> Option<Method> {
    match s.to_ascii_uppercase().as_str() {
        "GET" => Some(Method::Get),
        "POST" => Some(Method::Post),
        "PUT" => Some(Method::Put),
        "PATCH" => Some(Method::Patch),
        "DELETE" => Some(Method::Delete),
        "OPTIONS" => Some(Method::Options),
        "HEAD" => Some(Method::Head),
        _ => None,
    }
}

pub fn method_allowed(allowed: &[Method], got: Method) -> bool {
    allowed.contains(&got)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_common_methods() {
        assert_eq!(parse_method("get"), Some(Method::Get));
        assert_eq!(parse_method("DELETE"), Some(Method::Delete));
        assert!(parse_method("TRACE").is_none());
    }

    #[test]
    fn allow_list_gates() {
        let allowed = [Method::Get, Method::Head];
        assert!(method_allowed(&allowed, Method::Get));
        assert!(!method_allowed(&allowed, Method::Post));
    }
}
