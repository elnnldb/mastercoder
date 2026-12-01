//! Lab 07-02 — Minimal DNS JSON status field
//!
//! **WHY:** Status drives caching and retry; unknown statuses fail closed.
//! **WORKED EXAMPLE:** Parse `"Status": N` substring guard for lab façade.
//! **HARD MODE:** Wipe; rebuild `parse_dns_json_status`.

pub fn parse_dns_json_status(body: &[u8]) -> Result<u32, &'static str> {
    let s = std::str::from_utf8(body).map_err(|_| "utf8")?;
    if s.len() > 64_000 {
        return Err("oversize-body");
    }
    let needle = "\"Status\":";
    let pos = s.find(needle).ok_or("missing-status")?;
    let rest = s[pos + needle.len()..].trim_start();
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        return Err("bad-status");
    }
    digits.parse().map_err(|_| "bad-status")
}

pub fn status_noerror(status: u32) -> bool {
    status == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_zero() {
        let j = br#"{"Status":0,"Answer":[]}"#;
        assert_eq!(parse_dns_json_status(j), Ok(0));
        assert!(status_noerror(0));
    }

    #[test]
    fn missing_status() {
        assert_eq!(parse_dns_json_status(b"{}"), Err("missing-status"));
    }
}
