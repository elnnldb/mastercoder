//! Lab 02-02 — Reject unknown level
//!
//! **WHY:** Unknown severity must not silently become Info.
//! **WORKED EXAMPLE:** normalize returns Err on garbage.
//! **HARD MODE:** Wipe; rebuild normalize.
//! **FIDELITY:** Fail-closed severity normalize.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
    Fatal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LevelError {
    Unknown,
    Empty,
}

pub fn normalize(raw: &str) -> Result<Severity, LevelError> {
    if raw.trim().is_empty() {
        return Err(LevelError::Empty);
    }
    match raw.trim().to_ascii_lowercase().as_str() {
        "trace" => Ok(Severity::Trace),
        "debug" => Ok(Severity::Debug),
        "info" | "information" => Ok(Severity::Info),
        "warn" | "warning" => Ok(Severity::Warn),
        "error" | "err" => Ok(Severity::Error),
        "fatal" | "crit" | "critical" | "panic" => Ok(Severity::Fatal),
        _ => Err(LevelError::Unknown),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unknown() {
        assert_eq!(normalize("banana"), Err(LevelError::Unknown));
        assert_eq!(normalize("verbose"), Err(LevelError::Unknown));
    }

    #[test]
    fn rejects_empty() {
        assert_eq!(normalize("  "), Err(LevelError::Empty));
    }

    #[test]
    fn accepts_warn() {
        assert_eq!(normalize("warn"), Ok(Severity::Warn));
    }
}
