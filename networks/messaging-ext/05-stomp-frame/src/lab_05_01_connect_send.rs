//! Lab 05-01 — STOMP CONNECT / SEND frames
//!
//! **WHY:** STOMP 1.2 is a text frame protocol (command + headers + body + NUL).
//! **WORKED EXAMPLE:** Parse CONNECT and SEND golden frames.
//! **HARD MODE:** Wipe; rebuild.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StompFrame {
    pub command: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

pub fn parse_frame(raw: &[u8]) -> Option<StompFrame> {
    let nul = raw.iter().position(|&b| b == 0)?;
    let text = std::str::from_utf8(&raw[..nul]).ok()?;
    let mut lines = text.split("\n");
    let command = lines.next()?.trim_end_matches('\r').to_string();
    if command.is_empty() {
        return None;
    }
    let mut headers = Vec::new();
    for line in lines.by_ref() {
        let line = line.trim_end_matches('\r');
        if line.is_empty() {
            break;
        }
        let (k, v) = line.split_once(':')?;
        headers.push((k.to_string(), v.to_string()));
    }
    // remaining joined as body (after blank line consumed)
    // Prefer content-length if present for exact body from raw; else join remainder.
    let body = if let Some((_, cl)) = headers.iter().find(|(k, _)| k == "content-length") {
        let n: usize = cl.parse().ok()?;
        let header_end = text.find("\n\n").or_else(|| text.find("\r\n\r\n"))?;
        let start = if text[header_end..].starts_with("\r\n\r\n") {
            header_end + 4
        } else {
            header_end + 2
        };
        if start + n > nul {
            return None;
        }
        raw[start..start + n].to_vec()
    } else {
        lines.collect::<Vec<_>>().join("\n").into_bytes()
    };
    Some(StompFrame {
        command,
        headers,
        body,
    })
}

pub fn header<'a>(frame: &'a StompFrame, key: &str) -> Option<&'a str> {
    frame
        .headers
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_connect() {
        let raw = b"CONNECT\naccept-version:1.2\nhost:localhost\n\n\0";
        let f = parse_frame(raw).unwrap();
        assert_eq!(f.command, "CONNECT");
        assert_eq!(header(&f, "accept-version"), Some("1.2"));
        assert_eq!(header(&f, "host"), Some("localhost"));
    }

    #[test]
    fn parses_send_with_body() {
        let raw = b"SEND\ndestination:/queue/a\ncontent-length:5\n\nhello\0";
        let f = parse_frame(raw).unwrap();
        assert_eq!(f.command, "SEND");
        assert_eq!(header(&f, "destination"), Some("/queue/a"));
        assert_eq!(f.body, b"hello");
    }
}
