//! Lab 10-01 — WAF signature id match
//!
//! **WHY:** Defensive WAF engines match known signature IDs on requests.
//! **WORKED EXAMPLE:** Fire when request matches signature id catalog.
//! **HARD MODE:** Wipe; rebuild `Signature::matches`.
//! DEFENSIVE / AUTHORIZED LAB ONLY — NOT evasion / bypass cookbooks.

#[derive(Debug, Clone)]
pub struct SyntheticRequest {
    pub method: String,
    pub path: String,
    pub body_snippet: String,
}

#[derive(Debug, Clone)]
pub struct Signature {
    pub id: String,
    pub path_contains: String,
    pub body_contains: Option<String>,
}

impl Signature {
    pub fn matches(&self, req: &SyntheticRequest) -> bool {
        if !req.path.contains(&self.path_contains) {
            return false;
        }
        if let Some(ref needle) = self.body_contains {
            return req.body_snippet.contains(needle);
        }
        true
    }
}

pub fn first_signature<'a>(
    sigs: &'a [Signature],
    req: &SyntheticRequest,
) -> Option<&'a Signature> {
    sigs.iter().find(|s| s.matches(req))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hits_signature() {
        let req = SyntheticRequest {
            method: "POST".into(),
            path: "/search".into(),
            body_snippet: "q=1 OR 1=1".into(),
        };
        let sigs = [Signature {
            id: "WAF-SQLI-001".into(),
            path_contains: "/search".into(),
            body_contains: Some("OR 1=1".into()),
        }];
        let hit = first_signature(&sigs, &req).unwrap();
        assert_eq!(hit.id, "WAF-SQLI-001");
    }

    #[test]
    fn no_hit() {
        let req = SyntheticRequest {
            method: "GET".into(),
            path: "/health".into(),
            body_snippet: "".into(),
        };
        let sigs = [Signature {
            id: "WAF-SQLI-001".into(),
            path_contains: "/search".into(),
            body_contains: Some("OR 1=1".into()),
        }];
        assert!(first_signature(&sigs, &req).is_none());
    }
}
