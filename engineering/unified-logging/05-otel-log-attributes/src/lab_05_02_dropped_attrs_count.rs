//! Lab 05-02 — Dropped attrs count
//!
//! **WHY:** Truncation must be observable — never silent.
//! **WORKED EXAMPLE:** Cap attrs; increment dropped_attributes_count.
//! **HARD MODE:** Wipe; rebuild apply_attr_limit.
//! **FIDELITY:** Explicit drop count — OTel-like semantics sketch.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OtelLog {
    pub body: String,
    pub attributes: Vec<(String, String)>,
    pub dropped_attributes_count: u32,
}

pub fn apply_attr_limit(mut log: OtelLog, max_attrs: usize) -> OtelLog {
    if log.attributes.len() > max_attrs {
        let dropped = log.attributes.len() - max_attrs;
        log.attributes.truncate(max_attrs);
        log.dropped_attributes_count = log
            .dropped_attributes_count
            .saturating_add(dropped as u32);
    }
    log
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_drops_explicitly() {
        let log = OtelLog {
            body: "x".into(),
            attributes: vec![
                ("a".into(), "1".into()),
                ("b".into(), "2".into()),
                ("c".into(), "3".into()),
            ],
            dropped_attributes_count: 0,
        };
        let out = apply_attr_limit(log, 1);
        assert_eq!(out.attributes.len(), 1);
        assert_eq!(out.dropped_attributes_count, 2);
        assert_eq!(out.attributes[0].0, "a");
    }

    #[test]
    fn no_drop_under_cap() {
        let log = OtelLog {
            body: "x".into(),
            attributes: vec![("a".into(), "1".into())],
            dropped_attributes_count: 0,
        };
        let out = apply_attr_limit(log, 5);
        assert_eq!(out.dropped_attributes_count, 0);
        assert_eq!(out.attributes.len(), 1);
    }
}
