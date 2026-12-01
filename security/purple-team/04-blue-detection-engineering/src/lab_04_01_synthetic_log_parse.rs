//! Lab 04-01 — Parse synthetic telemetry lines
//!
//! **WHY:** Blue teams detect on logs — invent fixtures, never use real attack payloads.
//! **WORKED EXAMPLE:** Parse `ts|host|event|user|detail` synthetic lines.
//! **HARD MODE:** Wipe; rebuild parser.
//! AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TelemetryEvent {
    pub ts: String,
    pub host: String,
    pub event: String,
    pub user: String,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    BadFieldCount,
}

/// Synthetic format: `ts|host|event|user|detail`
pub fn parse_line(line: &str) -> Result<TelemetryEvent, ParseError> {
    let parts: Vec<&str> = line.split('|').collect();
    if parts.len() != 5 {
        return Err(ParseError::BadFieldCount);
    }
    Ok(TelemetryEvent {
        ts: parts[0].into(),
        host: parts[1].into(),
        event: parts[2].into(),
        user: parts[3].into(),
        detail: parts[4].into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_fixture() {
        let e = parse_line("2026-01-02T10:00:00Z|ws01|auth_fail|alice|mfa_reject").unwrap();
        assert_eq!(e.host, "ws01");
        assert_eq!(e.event, "auth_fail");
        assert_eq!(e.detail, "mfa_reject");
    }

    #[test]
    fn rejects_bad_count() {
        assert_eq!(parse_line("a|b|c"), Err(ParseError::BadFieldCount));
    }
}
