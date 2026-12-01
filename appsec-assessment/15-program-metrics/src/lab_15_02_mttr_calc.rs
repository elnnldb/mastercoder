//! Lab 15-02 — MTTR calculation
//!
//! **WHY:** MTTR measures remediation speed for closed findings (days).
//! **WORKED EXAMPLE:** average (closed_at - opened_at) in whole days.
//! **HARD MODE:** Wipe; rebuild MTTR from finding timelines.
//! AUTHORIZED ASSESSMENT ONLY — You only assess systems you own or have written authorization for.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FindingTimeline {
    pub id: String,
    pub opened_day: i64,
    pub closed_day: Option<i64>,
}

pub fn mttr_days(items: &[FindingTimeline]) -> Option<f64> {
    let mut durations = Vec::new();
    for it in items {
        if let Some(c) = it.closed_day {
            if c >= it.opened_day {
                durations.push((c - it.opened_day) as f64);
            }
        }
    }
    if durations.is_empty() {
        None
    } else {
        Some(durations.iter().sum::<f64>() / durations.len() as f64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn average_mttr() {
        let items = vec![
            FindingTimeline {
                id: "F-1".into(),
                opened_day: 0,
                closed_day: Some(10),
            },
            FindingTimeline {
                id: "F-2".into(),
                opened_day: 0,
                closed_day: Some(20),
            },
            FindingTimeline {
                id: "F-3".into(),
                opened_day: 5,
                closed_day: None,
            },
        ];
        assert_eq!(mttr_days(&items), Some(15.0));
    }

    #[test]
    fn none_when_unclosed() {
        let items = vec![FindingTimeline {
            id: "F-1".into(),
            opened_day: 0,
            closed_day: None,
        }];
        assert_eq!(mttr_days(&items), None);
    }
}
