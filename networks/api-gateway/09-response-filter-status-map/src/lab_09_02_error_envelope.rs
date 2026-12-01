//! Lab 09-02 — Error envelope builder
//!
//! **WHY:** Clients expect a stable error JSON shape from the edge.
//! **WORKED EXAMPLE:** Build `{error,code,message}` envelope.
//! **HARD MODE:** Wipe; rebuild envelope formatter.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorEnvelope {
    pub error: String,
    pub code: u16,
    pub message: String,
}

pub fn envelope(code: u16, error: &str, message: &str) -> ErrorEnvelope {
    ErrorEnvelope {
        error: error.to_string(),
        code,
        message: message.to_string(),
    }
}

pub fn render_json(e: &ErrorEnvelope) -> String {
    format!(
        "{{\"error\":\"{}\",\"code\":{},\"message\":\"{}\"}}",
        e.error, e.code, e.message
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_envelope() {
        let e = envelope(401, "unauthorized", "missing token");
        assert_eq!(e.code, 401);
        let j = render_json(&e);
        assert!(j.contains("\"code\":401"));
        assert!(j.contains("unauthorized"));
    }
}
