//! Lab 08-01 — RFC 7807-style problem details
//!
//! **WHY:** Ad-hoc JSON error shapes break clients across services.
//! **WORKED EXAMPLE:** Problem object with type/title/status/detail.
//! **HARD MODE:** No stack traces in public body; status range checked.
//!
//! Failure modes: stack-in-body · bad-status · empty-type

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub type_uri: String,
    pub title: String,
    pub status: u16,
    pub detail: String,
}

impl Problem {
    pub fn new(type_uri: &str, title: &str, status: u16, detail: &str) -> Result<Self, &'static str> {
        if type_uri.trim().is_empty() {
            return Err("empty-type");
        }
        if title.trim().is_empty() {
            return Err("empty-title");
        }
        if !(400..600).contains(&status) {
            return Err("bad-status");
        }
        if detail.to_ascii_lowercase().contains("stack backtrace")
            || detail.contains("\n   at ")
        {
            return Err("stack-in-body");
        }
        Ok(Self {
            type_uri: type_uri.into(),
            title: title.into(),
            status,
            detail: detail.into(),
        })
    }

    pub fn to_json_shape(&self) -> String {
        format!(
            r#"{{"type":"{}","title":"{}","status":{},"detail":"{}"}}"#,
            self.type_uri, self.title, self.status, self.detail
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_public_problem() {
        let p = Problem::new(
            "https://example.com/probs/out-of-credit",
            "Out of credit",
            403,
            "balance too low",
        )
        .unwrap();
        assert!(p.to_json_shape().contains("403"));
    }

    #[test]
    fn rejects_stack_and_bad_status() {
        assert_eq!(
            Problem::new("t", "x", 500, "boom\n   at foo").err(),
            Some("stack-in-body")
        );
        assert_eq!(Problem::new("t", "x", 200, "ok").err(), Some("bad-status"));
        assert_eq!(Problem::new("", "x", 400, "d").err(), Some("empty-type"));
    }
}
