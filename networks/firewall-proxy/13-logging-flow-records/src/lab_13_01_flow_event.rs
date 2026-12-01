//! Lab 13-01 — Deny/allow flow event schema
//!
//! **WHY:** Flow logs need a stable schema for SIEM ingest.
//! **WORKED EXAMPLE:** Structured allow/deny event.
//! **HARD MODE:** Wipe; rebuild `FlowEvent` + `action_str`.
//! DEFENSIVE / AUTHORIZED LAB ONLY.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlowAction {
    Allow,
    Deny,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlowEvent {
    pub ts: String,
    pub src: String,
    pub dst: String,
    pub sport: u16,
    pub dport: u16,
    pub proto: u8,
    pub action: FlowAction,
    pub rule_id: Option<String>,
}

impl FlowEvent {
    pub fn action_str(&self) -> &'static str {
        match self.action {
            FlowAction::Allow => "allow",
            FlowAction::Deny => "deny",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deny_event() {
        let e = FlowEvent {
            ts: "2026-01-01T00:00:00Z".into(),
            src: "10.0.0.1".into(),
            dst: "10.0.0.2".into(),
            sport: 50000,
            dport: 23,
            proto: 6,
            action: FlowAction::Deny,
            rule_id: None,
        };
        assert_eq!(e.action_str(), "deny");
    }
}
