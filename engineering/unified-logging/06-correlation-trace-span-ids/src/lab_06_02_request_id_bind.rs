//! Lab 06-02 — Request id bind
//!
//! **WHY:** HTTP request_id bridges edge and app logs.
//! **WORKED EXAMPLE:** bind_request_id sets correlation.request_id.
//! **HARD MODE:** Wipe; rebuild bind_request_id.
//! **FIDELITY:** Correlation field sketch.

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Correlation {
    pub trace_id: Option<String>,
    pub span_id: Option<String>,
    pub request_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogRecord {
    pub msg: String,
    pub correlation: Correlation,
}

pub fn bind_request_id(mut r: LogRecord, request_id: &str) -> Result<LogRecord, &'static str> {
    let id = request_id.trim();
    if id.is_empty() {
        return Err("request_id empty");
    }
    r.correlation.request_id = Some(id.to_string());
    Ok(r)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binds_request_id() {
        let r = LogRecord {
            msg: "hit".into(),
            correlation: Correlation::default(),
        };
        let out = bind_request_id(r, "req-42").unwrap();
        assert_eq!(out.correlation.request_id.as_deref(), Some("req-42"));
    }

    #[test]
    fn rejects_blank() {
        let r = LogRecord {
            msg: "hit".into(),
            correlation: Correlation::default(),
        };
        assert!(bind_request_id(r, "  ").is_err());
    }
}
