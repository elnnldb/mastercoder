//! Lab 03-02 — No silent drop
//!
//! **WHY:** Missing required field must Err, not omit.
//! **WORKED EXAMPLE:** encode fails closed when msg empty.
//! **HARD MODE:** Wipe; rebuild encode_checked.
//! **FIDELITY:** Lossless required-field encode gate.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogRecord {
    pub ts: u64,
    pub level: String,
    pub msg: String,
    pub service: String,
    pub env: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodeError {
    MissingRequired(&'static str),
}

fn escape_str(s: &str) -> String {
    let mut out = String::new();
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn encode_checked(r: &LogRecord) -> Result<String, EncodeError> {
    if r.level.trim().is_empty() {
        return Err(EncodeError::MissingRequired("level"));
    }
    if r.msg.trim().is_empty() {
        return Err(EncodeError::MissingRequired("msg"));
    }
    if r.service.trim().is_empty() {
        return Err(EncodeError::MissingRequired("service"));
    }
    if r.env.trim().is_empty() {
        return Err(EncodeError::MissingRequired("env"));
    }
    Ok(format!(
        "{{\"ts\":{},\"level\":{},\"msg\":{},\"service\":{},\"env\":{}}}\n",
        r.ts,
        escape_str(&r.level),
        escape_str(&r.msg),
        escape_str(&r.service),
        escape_str(&r.env),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_msg_without_omitting() {
        let r = LogRecord {
            ts: 1,
            level: "info".into(),
            msg: "".into(),
            service: "api".into(),
            env: "dev".into(),
        };
        assert_eq!(encode_checked(&r), Err(EncodeError::MissingRequired("msg")));
    }

    #[test]
    fn encodes_when_complete() {
        let r = LogRecord {
            ts: 1,
            level: "info".into(),
            msg: "ok".into(),
            service: "api".into(),
            env: "dev".into(),
        };
        let line = encode_checked(&r).unwrap();
        assert!(line.contains("\"msg\":\"ok\""));
        assert!(line.ends_with('\n'));
    }
}
