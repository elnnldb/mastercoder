//! Lab 11-02 — Detector fires on injected fixture
//!
//! **WHY:** Close the purple loop: fixture in → detection out → IR can start.
//! **WORKED EXAMPLE:** Rule matches fixture event string; returns detection id.
//! **HARD MODE:** Wipe; rebuild loop runner.
//! AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.

use crate::lab_11_01_fixture_injector::{inject, FixtureEvent, TelemetryBus};

#[derive(Debug, Clone)]
pub struct SimpleDetector {
    pub id: String,
    pub event_substring: String,
}

impl SimpleDetector {
    pub fn fire(&self, bus: &TelemetryBus) -> Vec<String> {
        bus.events
            .iter()
            .filter(|e| e.synthetic && e.event.contains(&self.event_substring))
            .map(|_| self.id.clone())
            .collect()
    }
}

pub fn purple_loop(scenario: &str, event: &str, det: &SimpleDetector) -> Vec<String> {
    let mut bus = TelemetryBus::default();
    inject(
        &mut bus,
        FixtureEvent {
            scenario: scenario.into(),
            event: event.into(),
            synthetic: true,
        },
    )
    .expect("synthetic inject");
    det.fire(&bus)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loop_fires() {
        let det = SimpleDetector {
            id: "DET-PURPLE-01".into(),
            event_substring: "mfa_reject".into(),
        };
        let hits = purple_loop("phish_cred", "auth_fail|mfa_reject", &det);
        assert_eq!(hits, vec!["DET-PURPLE-01".to_string()]);
    }

    #[test]
    fn no_fire() {
        let det = SimpleDetector {
            id: "DET-PURPLE-01".into(),
            event_substring: "mfa_reject".into(),
        };
        assert!(purple_loop("phish_cred", "login_ok", &det).is_empty());
    }
}
