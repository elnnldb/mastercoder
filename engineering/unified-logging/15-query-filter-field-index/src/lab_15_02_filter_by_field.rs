//! Lab 15-02 — Filter by field
//!
//! **WHY:** Query only records that own a field.
//! **WORKED EXAMPLE:** filter_has returns ids.
//! **HARD MODE:** Wipe; rebuild filter_has.
//! **FIDELITY:** Index lookup sketch.

use std::collections::BTreeMap;

pub type PresenceIndex = BTreeMap<String, Vec<usize>>;

pub fn filter_has(idx: &PresenceIndex, field: &str) -> Vec<usize> {
    idx.get(field).cloned().unwrap_or_default()
}

pub fn filter_has_all(idx: &PresenceIndex, fields: &[&str]) -> Vec<usize> {
    if fields.is_empty() {
        return vec![];
    }
    let mut iter = fields.iter().map(|f| filter_has(idx, f));
    let mut acc = iter.next().unwrap_or_default();
    for next in iter {
        acc.retain(|id| next.contains(id));
    }
    acc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_by_presence() {
        let mut idx = PresenceIndex::new();
        idx.insert("trace_id".into(), vec![0, 2]);
        idx.insert("service".into(), vec![0, 1]);
        assert_eq!(filter_has(&idx, "trace_id"), vec![0, 2]);
        assert_eq!(filter_has_all(&idx, &["trace_id", "service"]), vec![0]);
        assert!(filter_has(&idx, "missing").is_empty());
    }
}
