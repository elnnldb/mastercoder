//! Lab 02-01 — Trace→fatal map
//!
//! **WHY:** Synonyms must map to one canonical severity.
//! **WORKED EXAMPLE:** Map warn/warning → Warn; fatal/crit → Fatal.
//! **HARD MODE:** Wipe; rebuild normalize map.
//! **FIDELITY:** Closed severity set sketch (not RFC 5424 wire).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
    Fatal,
}

pub fn map_known(raw: &str) -> Option<Severity> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "trace" => Some(Severity::Trace),
        "debug" => Some(Severity::Debug),
        "info" | "information" => Some(Severity::Info),
        "warn" | "warning" => Some(Severity::Warn),
        "error" | "err" => Some(Severity::Error),
        "fatal" | "crit" | "critical" | "panic" => Some(Severity::Fatal),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_synonyms() {
        assert_eq!(map_known("WARNING"), Some(Severity::Warn));
        assert_eq!(map_known("crit"), Some(Severity::Fatal));
        assert_eq!(map_known("information"), Some(Severity::Info));
    }

    #[test]
    fn maps_full_ladder() {
        assert_eq!(map_known("trace"), Some(Severity::Trace));
        assert_eq!(map_known("debug"), Some(Severity::Debug));
        assert_eq!(map_known("error"), Some(Severity::Error));
    }
}
