//! Lab 14-01 — Syslog / EVTX-like field extract
//!
//! **WHY:** Heterogeneous logs share facility-ish fields before canonicalization.
//! **HARD MODE:** Parse a minimal syslog line into fields.
//! AUTHORIZED FORENSICS / DEFENSE ONLY — synthetic fixtures; no live unauthorized acquisition; no malware samples; no exploit PoCs.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyslogLike {
    pub ts: String,
    pub host: String,
    pub tag: String,
    pub message: String,
}

/// Minimal: `<ts> <host> <tag>: <message>`
pub fn parse_syslog_like(line: &str) -> Option<SyslogLike> {
    let mut parts = line.splitn(3, char::is_whitespace);
    let ts = parts.next()?.to_string();
    let host = parts.next()?.to_string();
    let rest = parts.next()?.trim();
    let (tag, message) = rest.split_once(':')?;
    Some(SyslogLike {
        ts,
        host,
        tag: tag.trim().to_string(),
        message: message.trim().to_string(),
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvtxLike {
    pub event_id: u32,
    pub provider: String,
    pub level: String,
    pub message: String,
}

pub fn validate_evtx_like(e: &EvtxLike) -> bool {
    e.event_id > 0 && !e.provider.is_empty() && !e.message.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn syslog_and_evtx() {
        let s = parse_syslog_like("2026-01-01T00:00:00Z host1 sshd: accepted").unwrap();
        assert_eq!(s.tag, "sshd");
        assert!(validate_evtx_like(&EvtxLike {
            event_id: 4624,
            provider: "Security".into(),
            level: "Info".into(),
            message: "logon".into(),
        }));
    }
}
