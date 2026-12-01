//! Lab 03-01 — Encode ordered JSON
//!
//! **WHY:** Stable key order keeps golden tests honest.
//! **WORKED EXAMPLE:** Keys emit in fixed order without serde.
//! **HARD MODE:** Wipe; rebuild encode_json_line.
//! **FIDELITY:** Minimal JSON encoder sketch (subset of RFC 8259).

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogRecord {
    pub ts: u64,
    pub level: String,
    pub msg: String,
    pub service: String,
    pub env: String,
}

fn escape_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Fixed key order: ts, level, msg, service, env.
pub fn encode_json_line(r: &LogRecord) -> String {
    format!(
        "{{\"ts\":{},\"level\":{},\"msg\":{},\"service\":{},\"env\":{}}}\n",
        r.ts,
        escape_str(&r.level),
        escape_str(&r.msg),
        escape_str(&r.service),
        escape_str(&r.env),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stable_key_order() {
        let r = LogRecord {
            ts: 10,
            level: "info".into(),
            msg: "hi".into(),
            service: "api".into(),
            env: "dev".into(),
        };
        let line = encode_json_line(&r);
        assert_eq!(
            line,
            "{\"ts\":10,\"level\":\"info\",\"msg\":\"hi\",\"service\":\"api\",\"env\":\"dev\"}\n"
        );
    }

    #[test]
    fn escapes_quotes() {
        let r = LogRecord {
            ts: 1,
            level: "info".into(),
            msg: "say \"hi\"".into(),
            service: "s".into(),
            env: "e".into(),
        };
        let line = encode_json_line(&r);
        assert!(line.contains("say \\\"hi\\\""));
    }
}
