//! Lab 11-01 — Synthetic attack fixture injector
//!
//! **WHY:** Purple loop starts by injecting labeled synthetic telemetry — not real malware.
//! **WORKED EXAMPLE:** Injector appends fixture events with `synthetic=true` label.
//! **HARD MODE:** Wipe; rebuild injector + label enforcement.
//! AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixtureEvent {
    pub scenario: String,
    pub event: String,
    pub synthetic: bool,
}

#[derive(Debug, Default)]
pub struct TelemetryBus {
    pub events: Vec<FixtureEvent>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InjectError {
    NotLabeledSynthetic,
    EmptyScenario,
}

pub fn inject(bus: &mut TelemetryBus, mut ev: FixtureEvent) -> Result<(), InjectError> {
    if ev.scenario.is_empty() {
        return Err(InjectError::EmptyScenario);
    }
    if !ev.synthetic {
        return Err(InjectError::NotLabeledSynthetic);
    }
    ev.synthetic = true;
    bus.events.push(ev);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn injects_labeled() {
        let mut bus = TelemetryBus::default();
        inject(
            &mut bus,
            FixtureEvent {
                scenario: "phish_cred".into(),
                event: "auth_fail|mfa_reject".into(),
                synthetic: true,
            },
        )
        .unwrap();
        assert_eq!(bus.events.len(), 1);
        assert!(bus.events[0].synthetic);
    }

    #[test]
    fn rejects_unlabeled() {
        let mut bus = TelemetryBus::default();
        assert_eq!(
            inject(
                &mut bus,
                FixtureEvent {
                    scenario: "x".into(),
                    event: "y".into(),
                    synthetic: false,
                },
            ),
            Err(InjectError::NotLabeledSynthetic)
        );
    }
}
