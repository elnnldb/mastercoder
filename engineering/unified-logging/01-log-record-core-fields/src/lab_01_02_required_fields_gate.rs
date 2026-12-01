//! Lab 01-02 — Required fields gate
//!
//! **WHY:** Empty service or missing level must fail closed.
//! **WORKED EXAMPLE:** validate_core rejects blanks.
//! **HARD MODE:** Wipe; rebuild validate_core.
//! **FIDELITY:** Required-field gate sketch.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogRecord {
    pub ts_unix_ms: u64,
    pub level: String,
    pub msg: String,
    pub service: String,
    pub env: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoreError {
    EmptyLevel,
    EmptyMsg,
    EmptyService,
    EmptyEnv,
}

pub fn validate_core(r: &LogRecord) -> Result<(), CoreError> {
    if r.level.trim().is_empty() {
        return Err(CoreError::EmptyLevel);
    }
    if r.msg.trim().is_empty() {
        return Err(CoreError::EmptyMsg);
    }
    if r.service.trim().is_empty() {
        return Err(CoreError::EmptyService);
    }
    if r.env.trim().is_empty() {
        return Err(CoreError::EmptyEnv);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn good() -> LogRecord {
        LogRecord {
            ts_unix_ms: 1,
            level: "info".into(),
            msg: "ok".into(),
            service: "api".into(),
            env: "dev".into(),
        }
    }

    #[test]
    fn accepts_complete() {
        assert!(validate_core(&good()).is_ok());
    }

    #[test]
    fn rejects_empty_service() {
        let mut r = good();
        r.service = "  ".into();
        assert_eq!(validate_core(&r), Err(CoreError::EmptyService));
    }

    #[test]
    fn rejects_empty_level() {
        let mut r = good();
        r.level.clear();
        assert_eq!(validate_core(&r), Err(CoreError::EmptyLevel));
    }
}
