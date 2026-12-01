//! Lab 10-02 — Match synthetic request fields
//!
//! **WHY:** Rules inspect method, headers, query as structured fields.
//! **WORKED EXAMPLE:** Field-equality + contains matchers.
//! **HARD MODE:** Wipe; rebuild `FieldRule::matches`.
//! DEFENSIVE / AUTHORIZED LAB ONLY — NOT evasion.

#[derive(Debug, Clone)]
pub struct RequestFields {
    pub method: String,
    pub path: String,
    pub user_agent: String,
    pub query: String,
}

#[derive(Debug, Clone)]
pub struct FieldRule {
    pub id: String,
    pub method: Option<String>,
    pub path_prefix: Option<String>,
    pub ua_contains: Option<String>,
    pub query_contains: Option<String>,
}

impl FieldRule {
    pub fn matches(&self, req: &RequestFields) -> bool {
        if let Some(ref m) = self.method {
            if !req.method.eq_ignore_ascii_case(m) {
                return false;
            }
        }
        if let Some(ref p) = self.path_prefix {
            if !req.path.starts_with(p) {
                return false;
            }
        }
        if let Some(ref ua) = self.ua_contains {
            if !req.user_agent.contains(ua) {
                return false;
            }
        }
        if let Some(ref q) = self.query_contains {
            if !req.query.contains(q) {
                return false;
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_rule_match() {
        let req = RequestFields {
            method: "GET".into(),
            path: "/admin/users".into(),
            user_agent: " syntest/1.0".into(),
            query: "debug=1".into(),
        };
        let rule = FieldRule {
            id: "WAF-ADMIN-01".into(),
            method: Some("GET".into()),
            path_prefix: Some("/admin".into()),
            ua_contains: None,
            query_contains: Some("debug=".into()),
        };
        assert!(rule.matches(&req));
    }

    #[test]
    fn method_mismatch() {
        let req = RequestFields {
            method: "POST".into(),
            path: "/admin".into(),
            user_agent: "x".into(),
            query: "".into(),
        };
        let rule = FieldRule {
            id: "r".into(),
            method: Some("GET".into()),
            path_prefix: Some("/admin".into()),
            ua_contains: None,
            query_contains: None,
        };
        assert!(!rule.matches(&req));
    }
}
