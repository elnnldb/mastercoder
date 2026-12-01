//! Lab 04-01 — RESP type line (simple strings / errors)
//!
//! **WHY:** First-byte dispatch must reject unknown types fail-closed.
//! **HARD MODE:** Wipe; rebuild `parse_resp_line`.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RespLine<'a> {
    Simple(&'a [u8]),
    Error(&'a [u8]),
}

pub fn parse_resp_line(buf: &[u8]) -> Result<RespLine<'_>, &'static str> {
    if buf.is_empty() {
        return Err("empty");
    }
    let end = buf.iter().position(|&b| b == b'\r').ok_or("no-crlf")?;
    if end + 1 >= buf.len() || buf[end + 1] != b'\n' {
        return Err("bad-crlf");
    }
    let payload = &buf[1..end];
    match buf[0] {
        b'+' => Ok(RespLine::Simple(payload)),
        b'-' => Ok(RespLine::Error(payload)),
        _ => Err("unsupported-type"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_ok() {
        let l = parse_resp_line(b"+OK\r\n").unwrap();
        assert_eq!(l, RespLine::Simple(b"OK"));
    }

    #[test]
    fn rejects_array() {
        assert_eq!(parse_resp_line(b"*2\r\n"), Err("unsupported-type"));
    }
}
