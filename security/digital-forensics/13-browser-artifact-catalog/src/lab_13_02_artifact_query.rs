//! Lab 13-02 — Query browser artifact catalog
//!
//! **WHY:** Examiners filter history by host and downloads by extension.
//! **HARD MODE:** Rebuild host extract + queries.
//! AUTHORIZED FORENSICS / DEFENSE ONLY — synthetic fixtures; no live unauthorized acquisition; no malware samples; no exploit PoCs.

use super::lab_13_01_browser_records::{DownloadRecord, HistoryRecord};

pub fn host_of_url(url: &str) -> Option<&str> {
    let rest = url.split("://").nth(1)?;
    Some(rest.split('/').next().unwrap_or(rest))
}

pub fn history_by_host<'a>(rows: &'a [HistoryRecord], host: &str) -> Vec<&'a HistoryRecord> {
    rows.iter()
        .filter(|h| host_of_url(&h.url) == Some(host))
        .collect()
}

pub fn downloads_with_ext<'a>(rows: &'a [DownloadRecord], ext: &str) -> Vec<&'a DownloadRecord> {
    rows.iter()
        .filter(|d| d.path.to_ascii_lowercase().ends_with(&ext.to_ascii_lowercase()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queries() {
        let hist = vec![
            HistoryRecord {
                url: "https://a.test/x".into(),
                title: "x".into(),
                visit_ts: 1,
            },
            HistoryRecord {
                url: "https://b.test/y".into(),
                title: "y".into(),
                visit_ts: 2,
            },
        ];
        assert_eq!(history_by_host(&hist, "a.test").len(), 1);
        let dl = vec![DownloadRecord {
            url: "https://a.test/f.PDF".into(),
            path: "/Downloads/f.PDF".into(),
            bytes: 1,
            end_ts: 3,
        }];
        assert_eq!(downloads_with_ext(&dl, ".pdf").len(), 1);
    }
}
