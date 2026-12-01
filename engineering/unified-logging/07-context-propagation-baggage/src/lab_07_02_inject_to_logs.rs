//! Lab 07-02 — Inject to logs
//!
//! **WHY:** Ctx must land on log fields, not only RPC headers.
//! **WORKED EXAMPLE:** inject_log_fields copies ids onto record.
//! **HARD MODE:** Wipe; rebuild inject helpers.
//! **FIDELITY:** Header↔log field injection sketch.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorrelationCtx {
    pub trace_id: String,
    pub span_id: String,
    pub sampled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LogFields {
    pub trace_id: Option<String>,
    pub span_id: Option<String>,
    pub sampled: Option<bool>,
}

pub fn inject_headers(ctx: &CorrelationCtx) -> String {
    let flags = if ctx.sampled { "01" } else { "00" };
    format!("00-{}-{}-{}", ctx.trace_id, ctx.span_id, flags)
}

pub fn inject_log_fields(ctx: &CorrelationCtx) -> LogFields {
    LogFields {
        trace_id: Some(ctx.trace_id.clone()),
        span_id: Some(ctx.span_id.clone()),
        sampled: Some(ctx.sampled),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn injects_header_and_fields() {
        let ctx = CorrelationCtx {
            trace_id: "a".repeat(32),
            span_id: "b".repeat(16),
            sampled: true,
        };
        let h = inject_headers(&ctx);
        assert!(h.starts_with("00-"));
        assert!(h.ends_with("-01"));
        let f = inject_log_fields(&ctx);
        assert_eq!(f.trace_id.as_deref(), Some(ctx.trace_id.as_str()));
        assert_eq!(f.sampled, Some(true));
    }
}
