//! Lab 12-01 — Chain of custody
//!
//! **WHY:** Assessment artifacts need an auditable custody trail.
//! **WORKED EXAMPLE:** append-only custody events (collected → transferred → archived).
//! **HARD MODE:** Wipe; rebuild custody log + validate order.
//! AUTHORIZED ASSESSMENT ONLY — You only assess systems you own or have written authorization for.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CustodyAction {
    Collected,
    Transferred,
    Reviewed,
    Archived,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustodyEvent {
    pub artifact_id: String,
    pub actor: String,
    pub action: CustodyAction,
    pub at: String,
}

#[derive(Debug, Clone, Default)]
pub struct CustodyLog {
    pub events: Vec<CustodyEvent>,
}

impl CustodyLog {
    pub fn record(&mut self, event: CustodyEvent) {
        self.events.push(event);
    }

    pub fn for_artifact(&self, id: &str) -> Vec<&CustodyEvent> {
        self.events.iter().filter(|e| e.artifact_id == id).collect()
    }
}

pub fn valid_sequence(actions: &[CustodyAction]) -> bool {
    if actions.is_empty() || actions[0] != CustodyAction::Collected {
        return false;
    }
    let mut seen_archive = false;
    for a in actions {
        if seen_archive {
            return false;
        }
        if *a == CustodyAction::Archived {
            seen_archive = true;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_trail() {
        let mut log = CustodyLog::default();
        log.record(CustodyEvent {
            artifact_id: "EV-1".into(),
            actor: "analyst".into(),
            action: CustodyAction::Collected,
            at: "2026-01-02T10:00:00Z".into(),
        });
        log.record(CustodyEvent {
            artifact_id: "EV-1".into(),
            actor: "lead".into(),
            action: CustodyAction::Reviewed,
            at: "2026-01-02T12:00:00Z".into(),
        });
        assert_eq!(log.for_artifact("EV-1").len(), 2);
    }

    #[test]
    fn sequence_rules() {
        assert!(valid_sequence(&[
            CustodyAction::Collected,
            CustodyAction::Transferred,
            CustodyAction::Archived
        ]));
        assert!(!valid_sequence(&[CustodyAction::Reviewed]));
        assert!(!valid_sequence(&[
            CustodyAction::Collected,
            CustodyAction::Archived,
            CustodyAction::Reviewed
        ]));
    }
}
