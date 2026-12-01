//! Lab 04-01 — MIME Content-Type boundary parse
//!
//! **WHY:** Multipart parts are delimited by boundary tokens (RFC 2046).
//! **WORKED EXAMPLE:** Extract boundary from Content-Type; reject missing/empty.
//! **HARD MODE:** Wipe; rebuild.

pub fn parse_boundary(content_type: &str) -> Option<String> {
    let lower = content_type.to_ascii_lowercase();
    if !lower.contains("multipart/") {
        return None;
    }
    for part in content_type.split(';') {
        let part = part.trim();
        let Some((k, v)) = part.split_once('=') else {
            continue;
        };
        if k.trim().eq_ignore_ascii_case("boundary") {
            let v = v.trim().trim_matches('"');
            if v.is_empty() || v.len() > 70 {
                return None; // RFC 2046 suggests <= 70
            }
            return Some(v.to_string());
        }
    }
    None
}

pub fn delimiter(boundary: &str) -> String {
    format!("--{boundary}")
}

pub fn close_delimiter(boundary: &str) -> String {
    format!("--{boundary}--")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_quoted_boundary() {
        let ct = "multipart/mixed; boundary=\"gc_bound_01\"";
        assert_eq!(parse_boundary(ct).as_deref(), Some("gc_bound_01"));
        assert_eq!(delimiter("gc_bound_01"), "--gc_bound_01");
        assert_eq!(close_delimiter("gc_bound_01"), "--gc_bound_01--");
    }

    #[test]
    fn rejects_non_multipart_or_missing() {
        assert!(parse_boundary("text/plain; charset=utf-8").is_none());
        assert!(parse_boundary("multipart/mixed").is_none());
        assert!(parse_boundary("multipart/mixed; boundary=").is_none());
    }
}
