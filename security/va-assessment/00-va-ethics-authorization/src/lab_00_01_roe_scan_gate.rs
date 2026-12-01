//! Lab 00-01 — RoE + written-auth gate for scans
//!
//! **WHY:** No vulnerability scan proceeds without written authorization + RoE + scope.
//! **WORKED EXAMPLE:** `scan_allowed` fails closed without RoE / written auth / scope.
//! **HARD MODE:** Wipe; rebuild gate from ScanEngagement fields alone.
//! AUTHORIZED VA ONLY — You only scan systems you own or have written authorization for. Findings are metadata only (plugin/CVE/CVSS/remediation). No exploit PoCs, weaponized plugins, WAF/scanner bypass, or real attack payloads.

#[derive(Debug, Clone)]
pub struct ScanEngagement {
    pub client: String,
    pub cidrs_or_hosts: Vec<String>,
    pub start_date: String,
    pub end_date: String,
    pub written_auth: bool,
    pub roe_accepted: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GateError {
    MissingWrittenAuth,
    RoeNotAccepted,
    EmptyScope,
}

/// Fail closed: scan forbidden unless written auth AND RoE are true and scope is non-empty.
pub fn scan_allowed(eng: &ScanEngagement) -> Result<(), GateError> {
    if !eng.written_auth {
        return Err(GateError::MissingWrittenAuth);
    }
    if !eng.roe_accepted {
        return Err(GateError::RoeNotAccepted);
    }
    if eng.cidrs_or_hosts.is_empty() {
        return Err(GateError::EmptyScope);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> ScanEngagement {
        ScanEngagement {
            client: "Acme".into(),
            cidrs_or_hosts: vec!["10.0.0.0/24".into()],
            start_date: "2026-01-01".into(),
            end_date: "2026-01-07".into(),
            written_auth: true,
            roe_accepted: true,
        }
    }

    #[test]
    fn green_path_with_roe() {
        assert_eq!(scan_allowed(&base()), Ok(()));
    }

    #[test]
    fn blocks_without_roe() {
        let mut e = base();
        e.roe_accepted = false;
        assert_eq!(scan_allowed(&e), Err(GateError::RoeNotAccepted));
    }

    #[test]
    fn blocks_without_written_auth() {
        let mut e = base();
        e.written_auth = false;
        assert_eq!(scan_allowed(&e), Err(GateError::MissingWrittenAuth));
    }

    #[test]
    fn blocks_empty_scope() {
        let mut e = base();
        e.cidrs_or_hosts.clear();
        assert_eq!(scan_allowed(&e), Err(GateError::EmptyScope));
    }
}
