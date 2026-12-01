//! Lab 16-01 — Forensics finding structure
//!
//! **WHY:** Findings need stable ids and evidence references.
//! **HARD MODE:** Validate Finding fields.
//! AUTHORIZED FORENSICS / DEFENSE ONLY — synthetic fixtures; no live unauthorized acquisition; no malware samples; no exploit PoCs.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub id: String,
    pub title: String,
    pub evidence_refs: Vec<String>,
    pub summary: String,
}

pub fn validate_finding(f: &Finding) -> bool {
    f.id.starts_with("DF-")
        && !f.title.is_empty()
        && !f.evidence_refs.is_empty()
        && f.evidence_refs.iter().all(|r| r.starts_with("EV-"))
        && !f.summary.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ok_finding() {
        assert!(validate_finding(&Finding {
            id: "DF-001".into(),
            title: "Deleted document carved".into(),
            evidence_refs: vec!["EV-12".into()],
            summary: "PNG carved from unallocated".into(),
        }));
    }
}
