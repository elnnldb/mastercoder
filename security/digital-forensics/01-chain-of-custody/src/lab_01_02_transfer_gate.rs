//! Lab 01-02 — Custody transfer gate
//!
//! **WHY:** Transfers require current custodian + receiver identity.
//! **HARD MODE:** Rebuild transfer validation from CustodyEntry alone.
//! AUTHORIZED FORENSICS / DEFENSE ONLY — synthetic fixtures; no live unauthorized acquisition; no malware samples; no exploit PoCs.

use super::lab_01_01_custody_log_append::{CustodyEntry, CustodyLog};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransferError {
    EmptyReceiver,
    WrongCurrentCustodian,
    Log(String),
}

pub fn transfer(
    log: &mut CustodyLog,
    evidence_id: &str,
    from: &str,
    to: &str,
    when_iso: &str,
) -> Result<(), TransferError> {
    if to.trim().is_empty() {
        return Err(TransferError::EmptyReceiver);
    }
    let current = log
        .entries()
        .iter()
        .rev()
        .find(|e| e.evidence_id == evidence_id)
        .map(|e| e.custodian.as_str());
    match current {
        Some(c) if c == from => {}
        Some(_) => return Err(TransferError::WrongCurrentCustodian),
        None => {
            if from.is_empty() {
                return Err(TransferError::WrongCurrentCustodian);
            }
        }
    }
    log.append(CustodyEntry {
        seq: 0,
        evidence_id: evidence_id.into(),
        custodian: to.into(),
        action: format!("transfer from {from}"),
        when_iso: when_iso.into(),
    })
    .map_err(|e| TransferError::Log(e.into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transfer_ok() {
        let mut log = CustodyLog::default();
        log.append(CustodyEntry {
            seq: 0,
            evidence_id: "EV-1".into(),
            custodian: "alice".into(),
            action: "seized".into(),
            when_iso: "2026-01-01T00:00:00Z".into(),
        })
        .unwrap();
        assert!(transfer(&mut log, "EV-1", "alice", "bob", "2026-01-02T00:00:00Z").is_ok());
        assert_eq!(log.entries().last().unwrap().custodian, "bob");
    }

    #[test]
    fn wrong_custodian_blocked() {
        let mut log = CustodyLog::default();
        log.append(CustodyEntry {
            seq: 0,
            evidence_id: "EV-1".into(),
            custodian: "alice".into(),
            action: "seized".into(),
            when_iso: "2026-01-01T00:00:00Z".into(),
        })
        .unwrap();
        assert_eq!(
            transfer(&mut log, "EV-1", "mallory", "bob", "t"),
            Err(TransferError::WrongCurrentCustodian)
        );
    }
}
