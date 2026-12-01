//! Lab 12-02 — Retention window gate
//!
//! **WHY:** Delete or anonymize when retention expires.
//! **WORKED EXAMPLE:** created+365d < now → expired.
//! **HARD MODE:** Rebuild retention checker.
//! DEFENSIVE ONLY.

#[derive(Debug, Clone, Copy)]
pub struct Record {
    pub created_ts: f64,
    pub retention_days: i64,
}

pub fn expired(rec: Record, now: f64) -> bool {
    now >= rec.created_ts + (rec.retention_days as f64) * 86400.0
}

pub fn action_for(rec: Record, now: f64) -> &'static str {
    if expired(rec, now) {
        "delete_or_anonymize"
    } else {
        "retain"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retention() {
        let r = Record { created_ts: 0.0, retention_days: 1 };
        assert!(!expired(r, 100.0));
        assert!(expired(r, 86400.0));
        assert_eq!(action_for(r, 86400.0), "delete_or_anonymize");
    }
}
