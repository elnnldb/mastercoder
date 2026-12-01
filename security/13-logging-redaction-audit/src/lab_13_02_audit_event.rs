//! Lab 13-02 — Immutable audit event
//!
//! **WHY:** Audit trails record who/what/when for forensics & compliance.
//! **WORKED EXAMPLE:** append-only list; events frozen.
//! **HARD MODE:** Rebuild audit log append API.
//! DEFENSIVE ONLY.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub struct AuditEvent {
    pub ts: f64,
    pub actor: String,
    pub action: String,
    pub resource: String,
    pub detail: BTreeMap<String, String>,
}

#[derive(Debug, Default)]
pub struct AuditLog {
    events: Vec<AuditEvent>,
}

impl AuditLog {
    pub fn append(&mut self, event: AuditEvent) {
        self.events.push(event);
    }

    pub fn events(&self) -> &[AuditEvent] {
        &self.events
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn append_only() {
        let mut log = AuditLog::default();
        let e = AuditEvent {
            ts: 1.0,
            actor: "alice".into(),
            action: "delete".into(),
            resource: "user/9".into(),
            detail: BTreeMap::from([("reason".into(), "gdpr".into())]),
        };
        log.append(e);
        assert_eq!(log.events()[0].actor, "alice");
        // Immutability of stored fields: clone and compare — Rust fields are not mutated in-place here.
        let mut e2 = log.events()[0].clone();
        e2.actor = "bob".into();
        assert_ne!(log.events()[0].actor, e2.actor);
    }
}
