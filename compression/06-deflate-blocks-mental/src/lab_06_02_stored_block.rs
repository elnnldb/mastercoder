//! Lab 06-02 — Stored block: LEN + NLEN (one's complement) + data

pub fn parse_stored_payload(buf: &[u8]) -> Result<&[u8], &'static str> {
    if buf.len() < 4 {
        return Err("short");
    }
    let len = u16::from_le_bytes([buf[0], buf[1]]);
    let nlen = u16::from_le_bytes([buf[2], buf[3]]);
    if nlen != !len {
        return Err("nlen mismatch");
    }
    let len = len as usize;
    if buf.len() < 4 + len {
        return Err("truncated");
    }
    Ok(&buf[4..4 + len])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stored_ok() {
        let data = b"hi";
        let len = 2u16;
        let mut buf = Vec::new();
        buf.extend_from_slice(&len.to_le_bytes());
        buf.extend_from_slice(&(!len).to_le_bytes());
        buf.extend_from_slice(data);
        assert_eq!(parse_stored_payload(&buf).unwrap(), b"hi");
        buf[2] ^= 1;
        assert!(parse_stored_payload(&buf).is_err());
    }
}
