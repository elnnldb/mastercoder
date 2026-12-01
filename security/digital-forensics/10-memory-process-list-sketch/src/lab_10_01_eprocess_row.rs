//! Lab 10-01 — EPROCESS-like name/pid/ppid row
//!
//! **WHY:** Memory process lists are taught as fixed fixture rows, not live dumps.
//! **HARD MODE:** Validate ProcessRow fields.
//! AUTHORIZED FORENSICS / DEFENSE ONLY — synthetic fixtures; no live unauthorized acquisition; no malware samples; no exploit PoCs.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessRow {
    pub name: String,
    pub pid: u32,
    pub ppid: u32,
}

pub fn validate_process_row(r: &ProcessRow) -> bool {
    !r.name.is_empty() && r.name.len() <= 15 && r.pid > 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_row() {
        assert!(validate_process_row(&ProcessRow {
            name: "explorer.exe".into(),
            pid: 1200,
            ppid: 800,
        }));
        assert!(!validate_process_row(&ProcessRow {
            name: "".into(),
            pid: 1,
            ppid: 0,
        }));
    }
}
