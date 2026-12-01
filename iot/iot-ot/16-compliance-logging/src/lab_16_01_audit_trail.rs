//! Lab 16-01 — Audit trail append
//!
//! **WHY:** OT changes need who/what/when — append-only audit beats mutable logs.
//! **WORKED EXAMPLE:** append events; list returns in order; no update API.
//! **HARD MODE:** Wipe; add actor roles; teach retention.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditEvent {
    pub ts: i64,
    pub actor: String,
    pub action: String,
    pub detail: String,
}

#[derive(Default)]
pub struct AuditTrail {
    events: Vec<AuditEvent>,
}

impl AuditTrail {
    pub fn new() -> Self { Self::default() }
    pub fn append(&mut self, event: AuditEvent) { self.events.push(event); }
    pub fn list(&self) -> &[AuditEvent] { &self.events }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn audit() {
        let mut a = AuditTrail::new();
        a.append(AuditEvent { ts: 1, actor: "eng".into(), action: "setpoint".into(), detail: "rpm=1000".into() });
        a.append(AuditEvent { ts: 2, actor: "eng".into(), action: "ack_alarm".into(), detail: "A1".into() });
        let actions: Vec<_> = a.list().iter().map(|e| e.action.as_str()).collect();
        assert_eq!(actions, vec!["setpoint", "ack_alarm"]);
    }
}

