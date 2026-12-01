//! Lab 12-01 — Mutex poison → Err
//!
//! **WHY:** Ignoring poison continues with corrupted shared state.
//! **HARD MODE:** Host façade maps poison flag to typed error.
//!
//! Failure modes: ignore-poison · clear-without-audit · empty-label

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SyncErr {
    Poisoned { lock: String },
    Cancelled,
    EmptyLabel,
}

pub fn lock_result(poisoned: bool, lock_name: &str) -> Result<(), SyncErr> {
    if lock_name.trim().is_empty() {
        return Err(SyncErr::EmptyLabel);
    }
    if poisoned {
        return Err(SyncErr::Poisoned {
            lock: lock_name.into(),
        });
    }
    Ok(())
}

pub fn recover_policy(err: &SyncErr, audit_cleared: bool) -> Result<&'static str, &'static str> {
    match err {
        SyncErr::Poisoned { .. } if audit_cleared => Ok("clear-and-continue"),
        SyncErr::Poisoned { .. } => Err("poison-uncleared"),
        SyncErr::Cancelled => Ok("propagate-cancel"),
        SyncErr::EmptyLabel => Err("empty-label"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn poison_maps() {
        let e = lock_result(true, "state").unwrap_err();
        assert!(matches!(e, SyncErr::Poisoned { .. }));
        assert_eq!(recover_policy(&e, false), Err("poison-uncleared"));
        assert_eq!(recover_policy(&e, true).unwrap(), "clear-and-continue");
    }

    #[test]
    fn clean_lock() {
        assert!(lock_result(false, "state").is_ok());
    }

    #[test]
    fn empty_label_closed() {
        assert_eq!(lock_result(false, "  "), Err(SyncErr::EmptyLabel));
    }
}
