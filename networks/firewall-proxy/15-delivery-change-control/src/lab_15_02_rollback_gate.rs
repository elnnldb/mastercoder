//! Lab 15-02 — Rollback approval gate
//!
//! **WHY:** Bad pushes need a verified prior revision + approval.
//! **WORKED EXAMPLE:** Rollback only with snapshot id + approver.
//! **HARD MODE:** Wipe; rebuild `rollback_allowed`.
//! DEFENSIVE / AUTHORIZED LAB ONLY.

#[derive(Debug, Clone)]
pub struct RollbackRequest {
    pub current_rev: String,
    pub target_rev: String,
    pub snapshot_verified: bool,
    pub incident_commander_ok: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RollbackError {
    SameRevision,
    SnapshotUnverified,
    MissingIcApproval,
}

pub fn rollback_allowed(req: &RollbackRequest) -> Result<(), RollbackError> {
    if req.current_rev == req.target_rev {
        return Err(RollbackError::SameRevision);
    }
    if !req.snapshot_verified {
        return Err(RollbackError::SnapshotUnverified);
    }
    if !req.incident_commander_ok {
        return Err(RollbackError::MissingIcApproval);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_verified_rollback() {
        let r = RollbackRequest {
            current_rev: "rev-12".into(),
            target_rev: "rev-11".into(),
            snapshot_verified: true,
            incident_commander_ok: true,
        };
        assert_eq!(rollback_allowed(&r), Ok(()));
    }

    #[test]
    fn blocks_unverified() {
        let r = RollbackRequest {
            current_rev: "rev-12".into(),
            target_rev: "rev-11".into(),
            snapshot_verified: false,
            incident_commander_ok: true,
        };
        assert_eq!(rollback_allowed(&r), Err(RollbackError::SnapshotUnverified));
    }

    #[test]
    fn blocks_same_rev() {
        let r = RollbackRequest {
            current_rev: "rev-12".into(),
            target_rev: "rev-12".into(),
            snapshot_verified: true,
            incident_commander_ok: true,
        };
        assert_eq!(rollback_allowed(&r), Err(RollbackError::SameRevision));
    }
}
