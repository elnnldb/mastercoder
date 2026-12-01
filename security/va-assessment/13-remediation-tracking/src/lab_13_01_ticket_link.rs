//! Lab 13-01 — Finding → ticket linkage
//!
//! **WHY:** Remediation tracking joins scanner findings to ITSM tickets.
//! **WORKED EXAMPLE:** RemediationLink struct + open check.
//! **HARD MODE:** Wipe; rebuild RemediationLink.
//! AUTHORIZED VA ONLY — You only scan systems you own or have written authorization for. Findings are metadata only (plugin/CVE/CVSS/remediation). No exploit PoCs, weaponized plugins, WAF/scanner bypass, or real attack payloads.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TicketStatus {
    Open,
    InProgress,
    Done,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemediationLink {
    pub finding_id: String,
    pub ticket_id: String,
    pub status: TicketStatus,
}

pub fn link_open(link: &RemediationLink) -> bool {
    !link.finding_id.is_empty()
        && !link.ticket_id.is_empty()
        && matches!(link.status, TicketStatus::Open | TicketStatus::InProgress)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_link() {
        let l = RemediationLink {
            finding_id: "F-9".into(),
            ticket_id: "INC-1".into(),
            status: TicketStatus::InProgress,
        };
        assert!(link_open(&l));
        let done = RemediationLink {
            status: TicketStatus::Done,
            ..l
        };
        assert!(!link_open(&done));
    }
}
