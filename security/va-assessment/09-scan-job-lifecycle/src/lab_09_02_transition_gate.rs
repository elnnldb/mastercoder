//! Lab 09-02 — Valid scan job transitions
//!
//! **WHY:** Job lifecycle must reject illegal transitions (e.g. Completed → Running).
//! **WORKED EXAMPLE:** `transition` gate on ScanJobState.
//! **HARD MODE:** Wipe; rebuild transition.
//! AUTHORIZED VA ONLY — You only scan systems you own or have written authorization for. Findings are metadata only (plugin/CVE/CVSS/remediation). No exploit PoCs, weaponized plugins, WAF/scanner bypass, or real attack payloads.

use crate::lab_09_01_job_states::ScanJobState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransitionError {
    Illegal { from: ScanJobState, to: ScanJobState },
}

pub fn transition(from: ScanJobState, to: ScanJobState) -> Result<ScanJobState, TransitionError> {
    let ok = matches!(
        (from, to),
        (ScanJobState::Queued, ScanJobState::Running)
            | (ScanJobState::Running, ScanJobState::Completed)
            | (ScanJobState::Running, ScanJobState::Failed)
            | (ScanJobState::Queued, ScanJobState::Failed)
    );
    if ok {
        Ok(to)
    } else {
        Err(TransitionError::Illegal { from, to })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn happy_path() {
        assert_eq!(
            transition(ScanJobState::Queued, ScanJobState::Running).unwrap(),
            ScanJobState::Running
        );
        assert_eq!(
            transition(ScanJobState::Running, ScanJobState::Completed).unwrap(),
            ScanJobState::Completed
        );
    }

    #[test]
    fn rejects_illegal() {
        assert!(transition(ScanJobState::Completed, ScanJobState::Running).is_err());
        assert!(transition(ScanJobState::Failed, ScanJobState::Queued).is_err());
    }
}
