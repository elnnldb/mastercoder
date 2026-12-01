//! Lab 04-01 — DLR fields
//!
//! **WHY:** Delivery receipts carry id / stat / err for submit outcomes.
//! **WORKED EXAMPLE:** Structured DLR fields + final-status check.
//! **HARD MODE:** Wipe; rebuild.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DlrFields {
    pub id: String,
    pub stat: String,
    pub err: String,
}

pub fn is_final_stat(stat: &str) -> bool {
    matches!(stat, "DELIVRD" | "EXPIRED" | "DELETED" | "UNDELIV" | "REJECTD")
}

pub fn validate_dlr(d: &DlrFields) -> Result<(), &'static str> {
    if d.id.is_empty() {
        return Err("empty id");
    }
    if d.stat.is_empty() {
        return Err("empty stat");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_delivered() {
        let d = DlrFields {
            id: "msg-1".into(),
            stat: "DELIVRD".into(),
            err: "000".into(),
        };
        assert!(validate_dlr(&d).is_ok());
        assert!(is_final_stat(&d.stat));
    }

    #[test]
    fn rejects_empty_id() {
        let d = DlrFields {
            id: String::new(),
            stat: "ACCEPTD".into(),
            err: "000".into(),
        };
        assert!(validate_dlr(&d).is_err());
        assert!(!is_final_stat("ACCEPTD"));
    }
}
