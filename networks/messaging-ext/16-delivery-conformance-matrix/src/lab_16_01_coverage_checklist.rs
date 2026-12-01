//! Lab 16-01 — Protocol coverage checklist
//!
//! **WHY:** Track delivery needs a gate that families were exercised.
//! **WORKED EXAMPLE:** Required protocol keys; report missing.
//! **HARD MODE:** Wipe; rebuild checklist.

pub const REQUIRED: &[&str] = &[
    "smtp", "imap", "mime", "stomp", "nats", "kafka", "mm4", "fix", "matrix",
    "activitypub", "irc", "webpush", "jms", "reassembly",
];

pub fn missing(covered: &[&str]) -> Vec<&'static str> {
    REQUIRED
        .iter()
        .copied()
        .filter(|r| !covered.iter().any(|c| c == r))
        .collect()
}

pub fn coverage_ratio(covered: &[&str]) -> f64 {
    let hit = REQUIRED
        .iter()
        .filter(|r| covered.iter().any(|c| c == *r))
        .count();
    hit as f64 / REQUIRED.len() as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_missing() {
        let m = missing(&["smtp", "imap"]);
        assert!(m.contains(&"fix"));
        assert!(!m.contains(&"smtp"));
    }

    #[test]
    fn full_coverage_ratio() {
        assert_eq!(coverage_ratio(REQUIRED), 1.0);
        assert!(coverage_ratio(&["smtp"]) < 0.2);
    }
}
