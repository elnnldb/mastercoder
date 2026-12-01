//! Lab 14-01 — Consumer-driven contract sketch
//!
//! **WHY:** SDK consumers encode expectations as contracts; providers verify them.
//! **WORKED EXAMPLE:** Pact-like interaction (request/response matchers).
//! **HARD MODE:** rebuild; match path + status + required fields.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Interaction {
    pub description: String,
    pub method: String,
    pub path: String,
    pub req_headers: Vec<(String, String)>,
    pub expected_status: u16,
    pub required_body_fields: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Observed {
    pub method: String,
    pub path: String,
    pub status: u16,
    pub body_fields: Vec<String>,
}

pub fn consumer_match(i: &Interaction, obs: &Observed) -> Result<(), Vec<String>> {
    let mut errs = Vec::new();
    if i.method != obs.method {
        errs.push("method".into());
    }
    if i.path != obs.path {
        errs.push("path".into());
    }
    if i.expected_status != obs.status {
        errs.push("status".into());
    }
    for f in &i.required_body_fields {
        if !obs.body_fields.contains(f) {
            errs.push(format!("field:{f}"));
        }
    }
    if errs.is_empty() {
        Ok(())
    } else {
        Err(errs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pact_pass_fail() {
        let i = Interaction {
            description: "get user".into(),
            method: "GET".into(),
            path: "/users/1".into(),
            req_headers: vec![("accept".into(), "application/json".into())],
            expected_status: 200,
            required_body_fields: vec!["id".into(), "email".into()],
        };
        let ok = Observed {
            method: "GET".into(),
            path: "/users/1".into(),
            status: 200,
            body_fields: vec!["id".into(), "email".into(), "name".into()],
        };
        assert!(consumer_match(&i, &ok).is_ok());
        let bad = Observed {
            method: "GET".into(),
            path: "/users/1".into(),
            status: 200,
            body_fields: vec!["id".into()],
        };
        assert!(consumer_match(&i, &bad).unwrap_err().contains(&"field:email".to_string()));
    }
}
