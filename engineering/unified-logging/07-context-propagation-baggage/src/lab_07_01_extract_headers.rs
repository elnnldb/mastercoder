//! Lab 07-01 — Extract headers
//!
//! **WHY:** Propagation fails closed on malformed traceparent.
//! **WORKED EXAMPLE:** Parse traceparent → ctx.
//! **HARD MODE:** Wipe; rebuild extract_traceparent.
//! **FIDELITY:** W3C-like header parse sketch — not full Trace Context.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorrelationCtx {
    pub trace_id: String,
    pub span_id: String,
    pub sampled: bool,
}

/// Minimal traceparent: version-traceid-spanid-flags (00-<32hex>-<16hex>-<2hex>)
pub fn extract_traceparent(header: &str) -> Result<CorrelationCtx, &'static str> {
    let parts: Vec<&str> = header.trim().split('-').collect();
    if parts.len() != 4 {
        return Err("malformed traceparent");
    }
    let (ver, tid, sid, flags) = (parts[0], parts[1], parts[2], parts[3]);
    if ver != "00" {
        return Err("unsupported version");
    }
    if tid.len() != 32 || !tid.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err("bad trace_id");
    }
    if sid.len() != 16 || !sid.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err("bad span_id");
    }
    if flags.len() != 2 || !flags.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err("bad flags");
    }
    let flag_byte = u8::from_str_radix(flags, 16).map_err(|_| "bad flags")?;
    Ok(CorrelationCtx {
        trace_id: tid.to_ascii_lowercase(),
        span_id: sid.to_ascii_lowercase(),
        sampled: flag_byte & 0x01 == 0x01,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_valid() {
        let h = format!("00-{}-{}-01", "a".repeat(32), "b".repeat(16));
        let ctx = extract_traceparent(&h).unwrap();
        assert_eq!(ctx.trace_id, "a".repeat(32));
        assert!(ctx.sampled);
    }

    #[test]
    fn rejects_malformed() {
        assert!(extract_traceparent("nope").is_err());
        assert!(extract_traceparent("00-short-span-01").is_err());
    }
}
