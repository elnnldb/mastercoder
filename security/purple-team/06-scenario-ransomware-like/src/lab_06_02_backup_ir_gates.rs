//! Lab 06-02 — Backup / IR readiness gates
//!
//! **WHY:** Recovery readiness is the defender answer to impact scenarios.
//! **WORKED EXAMPLE:** Fail closed if backups untested or IR contacts missing.
//! **HARD MODE:** Wipe; rebuild readiness gate.
//! AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.

#[derive(Debug, Clone)]
pub struct RecoveryReadiness {
    pub offline_backup: bool,
    pub restore_tested_days_ago: u32,
    pub ir_oncall_listed: bool,
    pub immutable_backup: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadyError {
    NoOfflineBackup,
    RestoreTestStale,
    NoIrOncall,
}

const MAX_RESTORE_TEST_AGE_DAYS: u32 = 90;

pub fn recovery_ready(r: &RecoveryReadiness) -> Result<(), ReadyError> {
    if !r.offline_backup {
        return Err(ReadyError::NoOfflineBackup);
    }
    if r.restore_tested_days_ago > MAX_RESTORE_TEST_AGE_DAYS {
        return Err(ReadyError::RestoreTestStale);
    }
    if !r.ir_oncall_listed {
        return Err(ReadyError::NoIrOncall);
    }
    Ok(())
}

pub fn strong_posture(r: &RecoveryReadiness) -> bool {
    recovery_ready(r).is_ok() && r.immutable_backup
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok_base() -> RecoveryReadiness {
        RecoveryReadiness {
            offline_backup: true,
            restore_tested_days_ago: 30,
            ir_oncall_listed: true,
            immutable_backup: true,
        }
    }

    #[test]
    fn ready_and_strong() {
        let r = ok_base();
        assert_eq!(recovery_ready(&r), Ok(()));
        assert!(strong_posture(&r));
    }

    #[test]
    fn stale_restore_fails() {
        let mut r = ok_base();
        r.restore_tested_days_ago = 120;
        assert_eq!(recovery_ready(&r), Err(ReadyError::RestoreTestStale));
    }

    #[test]
    fn missing_backup() {
        let mut r = ok_base();
        r.offline_backup = false;
        assert_eq!(recovery_ready(&r), Err(ReadyError::NoOfflineBackup));
    }
}
