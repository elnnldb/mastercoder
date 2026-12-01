//! Lab 08-02 — Sort super-timeline events
//!
//! **WHY:** Chronological order is the analyst's primary view.
//! **HARD MODE:** Stable sort by ts then kind then path.
//! AUTHORIZED FORENSICS / DEFENSE ONLY — synthetic fixtures; no live unauthorized acquisition; no malware samples; no exploit PoCs.

use super::lab_08_01_normalize_macb::TimelineEvent;

pub fn sort_timeline(mut events: Vec<TimelineEvent>) -> Vec<TimelineEvent> {
    events.sort_by(|a, b| {
        a.ts.cmp(&b.ts)
            .then(a.kind.cmp(&b.kind))
            .then(a.path.cmp(&b.path))
    });
    events
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_chrono() {
        let sorted = sort_timeline(vec![
            TimelineEvent { ts: 200, kind: 'M', path: "/b".into() },
            TimelineEvent { ts: 100, kind: 'A', path: "/a".into() },
            TimelineEvent { ts: 100, kind: 'B', path: "/a".into() },
        ]);
        assert_eq!(sorted[0].ts, 100);
        assert_eq!(sorted[0].kind, 'A');
        assert_eq!(sorted[1].kind, 'B');
        assert_eq!(sorted[2].ts, 200);
    }
}
