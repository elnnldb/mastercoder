//! Lab 04-02 — Header name/value slices
//!
//! **WHY:** Header views should borrow original bytes/str until rewrite.
//! **WORKED EXAMPLE:** Parse headers into (&str, &str) pairs.
//! **HARD MODE:** Wipe; rebuild `parse_headers`.
//! AUTHORIZED LAB ONLY — no mutation.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Header<'a> {
    pub name: &'a str,
    pub value: &'a str,
}

pub fn parse_headers(buf: &str) -> Vec<Header<'_>> {
    let mut out = Vec::new();
    let mut lines = buf.lines();
    let _ = lines.next(); // request line
    for line in lines {
        if line.is_empty() {
            break;
        }
        if let Some((n, v)) = line.split_once(':') {
            out.push(Header {
                name: n.trim(),
                value: v.trim(),
            });
        }
    }
    out
}

pub fn header_value<'a>(headers: &[Header<'a>], name: &str) -> Option<&'a str> {
    headers
        .iter()
        .find(|h| h.name.eq_ignore_ascii_case(name))
        .map(|h| h.value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn borrows_host() {
        let raw = "GET / HTTP/1.1\r\nHost: example.com\r\nUser-Agent: lab\r\n\r\n";
        let hs = parse_headers(raw);
        assert_eq!(header_value(&hs, "host"), Some("example.com"));
        assert_eq!(header_value(&hs, "User-Agent"), Some("lab"));
        assert!(raw.contains("Host: example.com"));
    }
}
