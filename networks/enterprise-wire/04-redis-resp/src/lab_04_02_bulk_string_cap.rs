//! Lab 04-02 — RESP bulk string with byte cap
//!
//! **WHY:** Declared bulk lengths are a classic memory-exhaustion vector.
//! **WORKED EXAMPLE:** Parse `$len\r\n` then cap before slicing payload.
//! **HARD MODE:** Wipe; rebuild `parse_bulk_string`.

pub fn parse_bulk_len(buf: &[u8], max: usize) -> Result<usize, &'static str> {
    if buf.first() != Some(&b'$') {
        return Err("not-bulk");
    }
    let end = buf.iter().position(|&b| b == b'\r').ok_or("no-crlf")?;
    if end + 1 >= buf.len() || buf[end + 1] != b'\n' {
        return Err("bad-crlf");
    }
    let digits = std::str::from_utf8(&buf[1..end]).map_err(|_| "utf8")?;
    if digits == "-1" {
        return Err("null-bulk");
    }
    let len: usize = digits.parse().map_err(|_| "bad-int")?;
    if len > max {
        return Err("oversize");
    }
    Ok(len)
}

pub fn bulk_total_bytes(declared: usize) -> usize {
    declared + 2 // trailing CRLF
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_len() {
        assert_eq!(parse_bulk_len(b"$5\r\n", 10), Ok(5));
    }

    #[test]
    fn oversize_denied() {
        assert_eq!(parse_bulk_len(b"$999\r\n", 64), Err("oversize"));
    }
}
