//! Lab 11-02 — Query connection table
//!
//! **WHY:** Filter by pid or remote port during memory triage.
//! **HARD MODE:** Rebuild filters on ConnRow slices.
//! AUTHORIZED FORENSICS / DEFENSE ONLY — synthetic fixtures; no live unauthorized acquisition; no malware samples; no exploit PoCs.

use super::lab_11_01_conn_row::{parse_endpoint, ConnRow};

pub fn by_pid<'a>(rows: &'a [ConnRow], pid: u32) -> Vec<&'a ConnRow> {
    rows.iter().filter(|r| r.pid == pid).collect()
}

pub fn by_remote_port<'a>(rows: &'a [ConnRow], port: u16) -> Vec<&'a ConnRow> {
    rows.iter()
        .filter(|r| parse_endpoint(&r.remote).map(|(_, p)| p) == Some(port))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters() {
        let rows = vec![
            ConnRow {
                proto: "tcp".into(),
                local: "10.0.0.2:50000".into(),
                remote: "203.0.113.1:443".into(),
                pid: 10,
                state: "ESTABLISHED".into(),
            },
            ConnRow {
                proto: "tcp".into(),
                local: "10.0.0.2:50001".into(),
                remote: "203.0.113.2:80".into(),
                pid: 11,
                state: "ESTABLISHED".into(),
            },
        ];
        assert_eq!(by_pid(&rows, 10).len(), 1);
        assert_eq!(by_remote_port(&rows, 443).len(), 1);
    }
}
