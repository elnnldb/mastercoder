//! Lab 01-01 — Append-only custody log
//!
//! **WHY:** Custody history must never rewrite prior entries.
//! **HARD MODE:** Rebuild append + reject-mutate checks.
//! AUTHORIZED FORENSICS / DEFENSE ONLY — synthetic fixtures; no live unauthorized acquisition; no malware samples; no exploit PoCs.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustodyEntry {
    pub seq: u64,
    pub evidence_id: String,
    pub custodian: String,
    pub action: String,
    pub when_iso: String,
}

#[derive(Debug, Default)]
pub struct CustodyLog {
    entries: Vec<CustodyEntry>,
}

impl CustodyLog {
    pub fn append(&mut self, mut e: CustodyEntry) -> Result<(), &'static str> {
        let next = self.entries.len() as u64 + 1;
        if e.seq != 0 && e.seq != next {
            return Err("seq must be next or zero");
        }
        e.seq = next;
        if e.evidence_id.is_empty() || e.custodian.is_empty() || e.action.is_empty() {
            return Err("required fields empty");
        }
        self.entries.push(e);
        Ok(())
    }

    pub fn entries(&self) -> &[CustodyEntry] {
        &self.entries
    }

    /// Simulated mutation attempt — always rejected for prior rows.
    pub fn try_rewrite(&mut self, seq: u64, _new_action: &str) -> Result<(), &'static str> {
        if self.entries.iter().any(|e| e.seq == seq) {
            Err("append-only: rewrite forbidden")
        } else {
            Err("unknown seq")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn append_and_reject_rewrite() {
        let mut log = CustodyLog::default();
        log.append(CustodyEntry {
            seq: 0,
            evidence_id: "EV-1".into(),
            custodian: "a".into(),
            action: "seized".into(),
            when_iso: "2026-01-01T00:00:00Z".into(),
        })
        .unwrap();
        assert_eq!(log.entries().len(), 1);
        assert!(log.try_rewrite(1, "tampered").is_err());
        assert_eq!(log.entries()[0].action, "seized");
    }
}
