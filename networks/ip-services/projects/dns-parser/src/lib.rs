//! DNS header + QNAME parse with caps (host goldens).

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DnsHeader {
    pub id: u16, pub flags: u16, pub qd: u16, pub an: u16, pub ns: u16, pub ar: u16,
}

pub fn parse_header(b: &[u8]) -> Result<DnsHeader, &'static str> {
    if b.len() < 12 { return Err("trunc"); }
    Ok(DnsHeader {
        id: u16::from_be_bytes([b[0], b[1]]),
        flags: u16::from_be_bytes([b[2], b[3]]),
        qd: u16::from_be_bytes([b[4], b[5]]),
        an: u16::from_be_bytes([b[6], b[7]]),
        ns: u16::from_be_bytes([b[8], b[9]]),
        ar: u16::from_be_bytes([b[10], b[11]]),
    })
}

pub fn parse_qname(b: &[u8], mut i: usize, max_labels: usize) -> Result<(String, usize), &'static str> {
    let mut labels = Vec::new();
    let mut jumps = 0;
    loop {
        if i >= b.len() { return Err("trunc"); }
        let len = b[i] as usize;
        if len == 0 { return Ok((labels.join("."), i + 1)); }
        if len >= 0xC0 { return Err("compression"); } // detect pointer; fail-closed in this lab
        if labels.len() >= max_labels { return Err("too-many-labels"); }
        i += 1;
        if i + len > b.len() { return Err("trunc"); }
        let lab = std::str::from_utf8(&b[i..i+len]).map_err(|_| "bad-utf8")?;
        if lab.is_empty() { return Err("empty-label"); }
        labels.push(lab.to_ascii_lowercase());
        i += len;
        jumps += 1;
        if jumps > 64 { return Err("loop"); }
    }
}

pub fn gate_counts(h: &DnsHeader, max_qd: u16, max_an: u16) -> Result<(), &'static str> {
    if h.qd > max_qd || h.an > max_an { return Err("count-cap"); }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn header_and_qname() {
        let mut b = vec![0x12,0x34, 0,0, 0,1, 0,0, 0,0, 0,0];
        b.extend_from_slice(&[3,b'w',b'w',b'w', 7,b'e',b'x',b'a',b'm',b'p',b'l',b'e', 3,b'c',b'o',b'm', 0]);
        let h = parse_header(&b).unwrap();
        assert_eq!(h.id, 0x1234);
        gate_counts(&h, 8, 32).unwrap();
        let (name, _) = parse_qname(&b, 12, 8).unwrap();
        assert_eq!(name, "www.example.com");
    }
    #[test]
    fn caps() {
        let h = DnsHeader { id:1, flags:0, qd:99, an:0, ns:0, ar:0 };
        assert_eq!(gate_counts(&h, 8, 32), Err("count-cap"));
        assert_eq!(parse_header(&[0u8; 11]), Err("trunc"));
    }
}
