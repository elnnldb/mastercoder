//! Lab 14-02 — Canonical LogEvent normalization
//!
//! **WHY:** One event shape feeds timelines and reports.
//! **HARD MODE:** Map syslog-like + EVTX-like into LogEvent.
//! AUTHORIZED FORENSICS / DEFENSE ONLY — synthetic fixtures; no live unauthorized acquisition; no malware samples; no exploit PoCs.

use super::lab_14_01_syslog_fields::{EvtxLike, SyslogLike};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogEvent {
    pub source: String,
    pub ts: String,
    pub host: String,
    pub facility: String,
    pub message: String,
    pub event_id: Option<u32>,
}

pub fn from_syslog(s: &SyslogLike) -> LogEvent {
    LogEvent {
        source: "syslog".into(),
        ts: s.ts.clone(),
        host: s.host.clone(),
        facility: s.tag.clone(),
        message: s.message.clone(),
        event_id: None,
    }
}

pub fn from_evtx(e: &EvtxLike, host: &str, ts: &str) -> LogEvent {
    LogEvent {
        source: "evtx".into(),
        ts: ts.into(),
        host: host.into(),
        facility: e.provider.clone(),
        message: e.message.clone(),
        event_id: Some(e.event_id),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::lab_14_01_syslog_fields::parse_syslog_like;

    #[test]
    fn normalize() {
        let s = parse_syslog_like("t h tag: msg").unwrap();
        let e = from_syslog(&s);
        assert_eq!(e.source, "syslog");
        let x = from_evtx(
            &EvtxLike {
                event_id: 1,
                provider: "P".into(),
                level: "I".into(),
                message: "m".into(),
            },
            "host",
            "t",
        );
        assert_eq!(x.event_id, Some(1));
    }
}
