//! Lab 15-02 — Triage SLA clock
//!
//! **WHY:** Incident/vuln mgmt enforces response SLAs by severity.
//! **WORKED EXAMPLE:** Critical → 24h; High → 72h; breach if now > due.
//! **HARD MODE:** Rebuild due_hours + is_breached.
//! DEFENSIVE ONLY.

use crate::lab_15_01_cve_intake::Intake;

pub fn sla_hours(severity: &str) -> u64 {
    match severity.to_ascii_lowercase().as_str() {
        "critical" => 24,
        "high" => 72,
        "medium" => 168,
        "low" => 336,
        _ => 168,
    }
}

pub fn due_at(received_unix: u64, severity: &str) -> u64 {
    received_unix + sla_hours(severity) * 3600
}

pub fn is_breached(received_unix: u64, severity: &str, now_unix: u64) -> bool {
    now_unix > due_at(received_unix, severity)
}

pub fn breached_intakes(items: &[(Intake, u64)], now: u64) -> Vec<String> {
    items
        .iter()
        .filter(|(i, recv)| is_breached(*recv, &i.severity, now))
        .map(|(i, _)| i.cve.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_15_01_cve_intake::Intake;

    #[test]
    fn critical_sla() {
        assert_eq!(sla_hours("critical"), 24);
        let due = due_at(1_000_000, "critical");
        assert_eq!(due, 1_000_000 + 24 * 3600);
    }

    #[test]
    fn breach_detected() {
        let i = Intake {
            cve: "CVE-1".into(),
            package: "x".into(),
            severity: "high".into(),
        };
        let recv = 0u64;
        let now = 73 * 3600;
        assert!(is_breached(recv, &i.severity, now));
        assert_eq!(breached_intakes(&[(i, recv)], now), vec!["CVE-1".to_string()]);
    }
}
