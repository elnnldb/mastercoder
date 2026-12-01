//! Lab 00-02 — Safety priority ordering
//!
//! **WHY:** In OT, safety > availability > integrity > confidentiality.
//! **WORKED EXAMPLE:** rank incidents; e-stop outranks telemetry loss.
//! **HARD MODE:** Wipe; add SIL note; teach fail-safe vs fail-secure.

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Priority {
    Confidentiality = 1,
    Integrity = 2,
    Availability = 3,
    Safety = 4,
}

pub fn incident_priority(incident: &str) -> Priority {
    match incident {
        "telemetry_gap" => Priority::Availability,
        "bad_setpoint" => Priority::Integrity,
        "credential_leak" => Priority::Confidentiality,
        "estop_fault" => Priority::Safety,
        _ => Priority::Confidentiality,
    }
}

pub fn worse<'a>(a: &'a str, b: &'a str) -> &'a str {
    if incident_priority(a) >= incident_priority(b) { a } else { b }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn safety_wins() {
        assert_eq!(worse("estop_fault", "telemetry_gap"), "estop_fault");
        assert_eq!(incident_priority("estop_fault"), Priority::Safety);
    }
}

