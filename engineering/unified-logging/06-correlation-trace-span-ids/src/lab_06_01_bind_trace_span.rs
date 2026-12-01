//! Lab 06-01 — Bind trace/span
//!
//! **WHY:** Logs without trace_id cannot join distributed traces.
//! **WORKED EXAMPLE:** Attach hex trace_id + span_id.
//! **HARD MODE:** Wipe; rebuild bind_trace_span.
//! **FIDELITY:** ID binding sketch — not a tracer SDK.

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

pub fn is_hex_len(s: &str, n: usize) -> bool {
    s.len() == n && s.chars().all(|c| c.is_ascii_hexdigit())
}

pub fn bind_trace_span(mut r: LogRecord, trace_id: &str, span_id: &str) -> Result<LogRecord, &'static str> {
    if !is_hex_len(trace_id, 32) {
        return Err("trace_id must be 32 hex chars");
    }
    if !is_hex_len(span_id, 16) {
        return Err("span_id must be 16 hex chars");
    }
    r.correlation.trace_id = Some(trace_id.to_ascii_lowercase());
    r.correlation.span_id = Some(span_id.to_ascii_lowercase());
    Ok(r)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binds_valid_ids() {
        let r = LogRecord {
            msg: "ok".into(),
            correlation: Correlation::default(),
        };
        let tid = "0".repeat(32);
        let sid = "a".repeat(16);
        let out = bind_trace_span(r, &tid, &sid).unwrap();
        assert_eq!(out.correlation.trace_id.as_deref(), Some(tid.as_str()));
        assert_eq!(out.correlation.span_id.as_deref(), Some(sid.as_str()));
    }

    #[test]
    fn rejects_short_trace() {
        let r = LogRecord {
            msg: "ok".into(),
            correlation: Correlation::default(),
        };
        assert!(bind_trace_span(r, "abc", &"a".repeat(16)).is_err());
    }
}
