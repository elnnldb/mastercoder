//! Lab 14-01 — Structured access log event
//!
//! **WHY:** Ops needs stable fields: method, path, status, latency, upstream.
//! **WORKED EXAMPLE:** AccessEvent + render as key=value line.
//! **HARD MODE:** Wipe; rebuild access event.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessEvent {
    pub method: String,
    pub path: String,
    pub status: u16,
    pub latency_ms: u64,
    pub upstream: String,
}

pub fn render(e: &AccessEvent) -> String {
    format!(
        "method={} path={} status={} latency_ms={} upstream={}",
        e.method, e.path, e.status, e.latency_ms, e.upstream
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_fields() {
        let e = AccessEvent {
            method: "GET".into(),
            path: "/v1/x".into(),
            status: 200,
            latency_ms: 12,
            upstream: "svc-a".into(),
        };
        let s = render(&e);
        assert!(s.contains("status=200"));
        assert!(s.contains("upstream=svc-a"));
    }
}
