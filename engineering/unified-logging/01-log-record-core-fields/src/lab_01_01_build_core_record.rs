//! Lab 01-01 — Build core record
//!
//! **WHY:** Core fields are the contract every sink can assume.
//! **WORKED EXAMPLE:** Construct LogRecord with ts/level/msg/service/env.
//! **HARD MODE:** Wipe; rebuild LogRecord builder.
//! **FIDELITY:** Host sketch of a unified core schema.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogRecord {
    pub ts_unix_ms: u64,
    pub level: String,
    pub msg: String,
    pub service: String,
    pub env: String,
}

pub fn build_core(
    ts_unix_ms: u64,
    level: &str,
    msg: &str,
    service: &str,
    env: &str,
) -> LogRecord {
    LogRecord {
        ts_unix_ms,
        level: level.to_string(),
        msg: msg.to_string(),
        service: service.to_string(),
        env: env.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_all_core_fields() {
        let r = build_core(1_700_000_000_000, "info", "hello", "api", "prod");
        assert_eq!(r.ts_unix_ms, 1_700_000_000_000);
        assert_eq!(r.level, "info");
        assert_eq!(r.msg, "hello");
        assert_eq!(r.service, "api");
        assert_eq!(r.env, "prod");
    }
}
