//! Lab 11-02 — Export chunks / pages
//!
//! **WHY:** Large exports arrive in chunks — IR must page until exhausted.
//! **WORKED EXAMPLE:** chunk_page + has_more from total/page_size.
//! **HARD MODE:** Wipe; rebuild ExportChunk helpers.
//! AUTHORIZED VA ONLY — You only scan systems you own or have written authorization for. Findings are metadata only (plugin/CVE/CVSS/remediation). No exploit PoCs, weaponized plugins, WAF/scanner bypass, or real attack payloads.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportChunk {
    pub job_uuid: String,
    pub page: u32,
    pub page_size: u32,
    pub total: u32,
    pub finding_ids: Vec<String>,
}

pub fn has_more(chunk: &ExportChunk) -> bool {
    let consumed = chunk.page.saturating_mul(chunk.page_size);
    consumed < chunk.total
}

pub fn next_page(chunk: &ExportChunk) -> Option<u32> {
    if has_more(chunk) {
        Some(chunk.page + 1)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paging() {
        let c = ExportChunk {
            job_uuid: "u1".into(),
            page: 1,
            page_size: 100,
            total: 250,
            finding_ids: (0..100).map(|i| format!("f{i}")).collect(),
        };
        assert!(has_more(&c));
        assert_eq!(next_page(&c), Some(2));
        let last = ExportChunk {
            page: 3,
            finding_ids: (0..50).map(|i| format!("f{i}")).collect(),
            ..c
        };
        assert!(!has_more(&last));
        assert_eq!(next_page(&last), None);
    }
}
