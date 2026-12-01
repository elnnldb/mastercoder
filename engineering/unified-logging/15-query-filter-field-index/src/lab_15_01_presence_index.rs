//! Lab 15-01 — Presence index
//!
//! **WHY:** Presence beats full-text for structured filters.
//! **WORKED EXAMPLE:** Build map field→record ids.
//! **HARD MODE:** Wipe; rebuild build_presence_index.
//! **FIDELITY:** In-memory presence index sketch.

use std::collections::BTreeMap;

pub type PresenceIndex = BTreeMap<String, Vec<usize>>;

pub fn build_presence_index(records: &[Vec<(String, String)>]) -> PresenceIndex {
    let mut idx = PresenceIndex::new();
    for (id, fields) in records.iter().enumerate() {
        for (k, _) in fields {
            idx.entry(k.clone()).or_default().push(id);
        }
    }
    idx
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indexes_field_presence() {
        let records = vec![
            vec![("service".into(), "api".into()), ("trace_id".into(), "t1".into())],
            vec![("service".into(), "worker".into())],
            vec![("trace_id".into(), "t2".into())],
        ];
        let idx = build_presence_index(&records);
        assert_eq!(idx.get("service").unwrap(), &vec![0, 1]);
        assert_eq!(idx.get("trace_id").unwrap(), &vec![0, 2]);
    }
}
