//! Lab 10-02 — Process table from fixture
//!
//! **WHY:** Analysts query pid/ppid graphs from structured memory artifacts.
//! **HARD MODE:** Index by pid + list children.
//! AUTHORIZED FORENSICS / DEFENSE ONLY — synthetic fixtures; no live unauthorized acquisition; no malware samples; no exploit PoCs.

use super::lab_10_01_eprocess_row::ProcessRow;

pub fn find_by_pid(table: &[ProcessRow], pid: u32) -> Option<&ProcessRow> {
    table.iter().find(|r| r.pid == pid)
}

pub fn children_of(table: &[ProcessRow], ppid: u32) -> Vec<&ProcessRow> {
    table.iter().filter(|r| r.ppid == ppid).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_queries() {
        let t = vec![
            ProcessRow { name: "system".into(), pid: 4, ppid: 0 },
            ProcessRow { name: "smss.exe".into(), pid: 300, ppid: 4 },
            ProcessRow { name: "csrss.exe".into(), pid: 400, ppid: 300 },
        ];
        assert_eq!(find_by_pid(&t, 300).unwrap().name, "smss.exe");
        assert_eq!(children_of(&t, 4).len(), 1);
    }
}
