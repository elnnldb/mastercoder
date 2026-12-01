//! Lab 08-01 — Normalize MACB timestamps into timeline events
//!
//! **WHY:** Super-timelines flatten mtime/atime/ctime/btime into typed events.
//! **HARD MODE:** Expand MacbRecord → Vec<TimelineEvent>.
//! AUTHORIZED FORENSICS / DEFENSE ONLY — synthetic fixtures; no live unauthorized acquisition; no malware samples; no exploit PoCs.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MacbRecord {
    pub path: String,
    pub mtime: Option<i64>,
    pub atime: Option<i64>,
    pub ctime: Option<i64>,
    pub btime: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimelineEvent {
    pub ts: i64,
    pub kind: char,
    pub path: String,
}

pub fn normalize_macb(r: &MacbRecord) -> Vec<TimelineEvent> {
    let mut out = Vec::new();
    for (kind, ts) in [('M', r.mtime), ('A', r.atime), ('C', r.ctime), ('B', r.btime)] {
        if let Some(ts) = ts {
            out.push(TimelineEvent {
                ts,
                kind,
                path: r.path.clone(),
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expands_present_only() {
        let ev = normalize_macb(&MacbRecord {
            path: "/a".into(),
            mtime: Some(100),
            atime: None,
            ctime: Some(90),
            btime: Some(80),
        });
        assert_eq!(ev.len(), 3);
        assert_eq!(ev[0].kind, 'M');
        assert_eq!(ev[1].kind, 'C');
        assert_eq!(ev[2].kind, 'B');
    }
}
