//! Lab 04-02 — Detection rule on synthetic events
//!
//! **WHY:** Rules map fields → alerts; test against fixtures you invent.
//! **WORKED EXAMPLE:** Fire when event matches + detail contains token.
//! **HARD MODE:** Wipe; rebuild `DetectionRule::matches`.
//! AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.

use crate::lab_04_01_synthetic_log_parse::TelemetryEvent;

#[derive(Debug, Clone)]
pub struct DetectionRule {
    pub id: String,
    pub event_name: String,
    pub detail_contains: String,
    pub severity: &'static str,
}

impl DetectionRule {
    pub fn matches(&self, ev: &TelemetryEvent) -> bool {
        ev.event == self.event_name && ev.detail.contains(&self.detail_contains)
    }
}

pub fn first_hit<'a>(rules: &'a [DetectionRule], ev: &TelemetryEvent) -> Option<&'a DetectionRule> {
    rules.iter().find(|r| r.matches(ev))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_04_01_synthetic_log_parse::parse_line;

    #[test]
    fn rule_fires_on_fixture() {
        let ev = parse_line("2026-01-02T10:00:00Z|ws01|auth_fail|alice|mfa_reject").unwrap();
        let rules = [DetectionRule {
            id: "DET-MFA-01".into(),
            event_name: "auth_fail".into(),
            detail_contains: "mfa_reject".into(),
            severity: "medium",
        }];
        let hit = first_hit(&rules, &ev).unwrap();
        assert_eq!(hit.id, "DET-MFA-01");
        assert!(hit.matches(&ev));
    }

    #[test]
    fn no_hit() {
        let ev = parse_line("2026-01-02T10:00:00Z|ws01|login_ok|alice|ok").unwrap();
        let rules = [DetectionRule {
            id: "DET-MFA-01".into(),
            event_name: "auth_fail".into(),
            detail_contains: "mfa_reject".into(),
            severity: "medium",
        }];
        assert!(first_hit(&rules, &ev).is_none());
    }
}
