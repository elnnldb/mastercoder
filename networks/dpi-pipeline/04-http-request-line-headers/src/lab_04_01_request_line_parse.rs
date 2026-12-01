//! Lab 04-01 — Request-line parse (borrow)
//!
//! **WHY:** Inspection must not mutate capture bytes before rewrite stage.
//! **WORKED EXAMPLE:** Split method/target/version from first line.
//! **HARD MODE:** Wipe; rebuild `parse_request_line`.
//! AUTHORIZED LAB ONLY — RFC 9110 sketch.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestLine<'a> {
    pub method: &'a str,
    pub target: &'a str,
    pub version: &'a str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpParseError {
    Truncated,
    BadRequestLine,
}

pub fn parse_request_line(buf: &str) -> Result<RequestLine<'_>, HttpParseError> {
    let line = buf.lines().next().ok_or(HttpParseError::Truncated)?;
    let mut parts = line.split_whitespace();
    let method = parts.next().ok_or(HttpParseError::BadRequestLine)?;
    let target = parts.next().ok_or(HttpParseError::BadRequestLine)?;
    let version = parts.next().ok_or(HttpParseError::BadRequestLine)?;
    if parts.next().is_some() {
        return Err(HttpParseError::BadRequestLine);
    }
    Ok(RequestLine {
        method,
        target,
        version,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_get() {
        let raw = "GET /index HTTP/1.1\r\nHost: a\r\n\r\n";
        let rl = parse_request_line(raw).unwrap();
        assert_eq!(rl.method, "GET");
        assert_eq!(rl.target, "/index");
        assert_eq!(rl.version, "HTTP/1.1");
        // original unchanged
        assert!(raw.starts_with("GET /index HTTP/1.1"));
    }
}
