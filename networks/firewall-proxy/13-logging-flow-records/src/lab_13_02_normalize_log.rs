//! Lab 13-02 — Normalize flow log records
//!
//! **WHY:** Vendor formats differ; normalize to one line shape.
//! **WORKED EXAMPLE:** Parse `action|src|dst|dport|rule` → FlowEvent.
//! **HARD MODE:** Wipe; rebuild `normalize_line`.
//! DEFENSIVE / AUTHORIZED LAB ONLY.

use crate::lab_13_01_flow_event::{FlowAction, FlowEvent};

pub fn normalize_line(line: &str) -> Option<FlowEvent> {
    let parts: Vec<&str> = line.split('|').collect();
    if parts.len() != 5 {
        return None;
    }
    let action = match parts[0] {
        "allow" | "ALLOW" => FlowAction::Allow,
        "deny" | "DENY" => FlowAction::Deny,
        _ => return None,
    };
    let dport: u16 = parts[3].parse().ok()?;
    let rule = parts[4];
    Some(FlowEvent {
        ts: "normalized".into(),
        src: parts[1].into(),
        dst: parts[2].into(),
        sport: 0,
        dport,
        proto: 6,
        action,
        rule_id: if rule.is_empty() || rule == "-" {
            None
        } else {
            Some(rule.into())
        },
    })
}

pub fn normalize_batch(lines: &[&str]) -> Vec<FlowEvent> {
    lines.iter().filter_map(|l| normalize_line(l)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_deny() {
        let e = normalize_line("deny|10.0.0.1|10.0.0.2|23|-").unwrap();
        assert_eq!(e.action, FlowAction::Deny);
        assert_eq!(e.dport, 23);
        assert!(e.rule_id.is_none());
    }

    #[test]
    fn batch() {
        let out = normalize_batch(&[
            "allow|10.0.0.1|10.0.0.2|443|web",
            "bad",
            "DENY|10.0.0.3|10.0.0.4|22|ssh-deny",
        ]);
        assert_eq!(out.len(), 2);
        assert_eq!(out[0].rule_id.as_deref(), Some("web"));
        assert_eq!(out[1].action, FlowAction::Deny);
    }
}
