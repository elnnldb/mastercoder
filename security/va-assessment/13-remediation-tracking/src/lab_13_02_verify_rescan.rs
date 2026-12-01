//! Lab 13-02 — Verify via rescan status
//!
//! **WHY:** Closure requires evidence the finding is gone on a follow-up scan.
//! **WORKED EXAMPLE:** VerifyResult from still_present flag + ticket done.
//! **HARD MODE:** Wipe; rebuild verify_remediation.
//! AUTHORIZED VA ONLY — You only scan systems you own or have written authorization for. Findings are metadata only (plugin/CVE/CVSS/remediation). No exploit PoCs, weaponized plugins, WAF/scanner bypass, or real attack payloads.

use crate::lab_13_01_ticket_link::{RemediationLink, TicketStatus};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerifyResult {
    VerifiedFixed,
    StillPresent,
    TicketNotDone,
}

pub fn verify_remediation(link: &RemediationLink, still_present_on_rescan: bool) -> VerifyResult {
    if link.status != TicketStatus::Done {
        return VerifyResult::TicketNotDone;
    }
    if still_present_on_rescan {
        VerifyResult::StillPresent
    } else {
        VerifyResult::VerifiedFixed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verify_paths() {
        let open = RemediationLink {
            finding_id: "F".into(),
            ticket_id: "T".into(),
            status: TicketStatus::Open,
        };
        assert_eq!(verify_remediation(&open, false), VerifyResult::TicketNotDone);
        let done = RemediationLink {
            status: TicketStatus::Done,
            ..open
        };
        assert_eq!(verify_remediation(&done, true), VerifyResult::StillPresent);
        assert_eq!(verify_remediation(&done, false), VerifyResult::VerifiedFixed);
    }
}
