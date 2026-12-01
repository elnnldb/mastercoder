//! Lab 11-01 — Export job UUID sketch
//!
//! **WHY:** Cloud-style VA platforms export findings via async UUID jobs.
//! **WORKED EXAMPLE:** ExportJob with uuid + status (fixture ids only).
//! **HARD MODE:** Wipe; rebuild ExportJob + is_ready.
//! AUTHORIZED VA ONLY — You only scan systems you own or have written authorization for. Findings are metadata only (plugin/CVE/CVSS/remediation). No exploit PoCs, weaponized plugins, WAF/scanner bypass, or real attack payloads.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportStatus {
    Queued,
    Processing,
    Ready,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportJob {
    pub job_uuid: String,
    pub status: ExportStatus,
    pub format: String,
}

pub fn is_ready(job: &ExportJob) -> bool {
    job.status == ExportStatus::Ready && !job.job_uuid.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ready_gate() {
        let j = ExportJob {
            job_uuid: "550e8400-e29b-41d4-a716-446655440000".into(),
            status: ExportStatus::Ready,
            format: "json".into(),
        };
        assert!(is_ready(&j));
        let mut bad = j.clone();
        bad.status = ExportStatus::Processing;
        assert!(!is_ready(&bad));
    }
}
