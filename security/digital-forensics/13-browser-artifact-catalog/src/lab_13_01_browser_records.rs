//! Lab 13-01 — Browser history / download / cookie record structs
//!
//! **WHY:** Artifact catalogs unify common browser record shapes.
//! **HARD MODE:** Validate each record type.
//! AUTHORIZED FORENSICS / DEFENSE ONLY — synthetic fixtures; no live unauthorized acquisition; no malware samples; no exploit PoCs.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryRecord {
    pub url: String,
    pub title: String,
    pub visit_ts: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownloadRecord {
    pub url: String,
    pub path: String,
    pub bytes: u64,
    pub end_ts: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CookieRecord {
    pub host: String,
    pub name: String,
    pub value: String,
    pub expires_ts: i64,
}

pub fn validate_history(h: &HistoryRecord) -> bool {
    h.url.starts_with("http") && h.visit_ts > 0
}

pub fn validate_download(d: &DownloadRecord) -> bool {
    d.url.starts_with("http") && !d.path.is_empty()
}

pub fn validate_cookie(c: &CookieRecord) -> bool {
    !c.host.is_empty() && !c.name.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_ok() {
        assert!(validate_history(&HistoryRecord {
            url: "https://example.test".into(),
            title: "Ex".into(),
            visit_ts: 1,
        }));
        assert!(validate_download(&DownloadRecord {
            url: "https://example.test/a.bin".into(),
            path: "/tmp/a.bin".into(),
            bytes: 10,
            end_ts: 2,
        }));
        assert!(validate_cookie(&CookieRecord {
            host: "example.test".into(),
            name: "sid".into(),
            value: "x".into(),
            expires_ts: 9,
        }));
    }
}
