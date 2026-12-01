//! HTTP Host rewrite + IPv4 checksum repair — AUTHORIZED LAB ONLY.

pub fn rewrite_host(req: &str, host: &str) -> String {
    let mut out = String::new();
    for (i, line) in req.split_inclusive('\n').enumerate() {
        let t = line.trim_end_matches(['\r','\n']);
        if i > 0 && t.to_ascii_lowercase().starts_with("host:") {
            let end = if line.ends_with("\r\n") { "\r\n" } else if line.ends_with('\n') { "\n" } else { "" };
            out.push_str("Host: "); out.push_str(host); out.push_str(end);
        } else { out.push_str(line); }
    }
    out
}

pub fn ipv4_checksum(header: &[u8]) -> u16 {
    let mut tmp = header.to_vec();
    if tmp.len() >= 12 { tmp[10]=0; tmp[11]=0; }
    let mut sum: u32 = 0;
    for c in tmp.chunks(2) {
        let w = if c.len()==2 { u16::from_be_bytes([c[0],c[1]]) } else { (c[0] as u16)<<8 };
        sum += w as u32;
    }
    while sum >> 16 != 0 { sum = (sum & 0xffff) + (sum >> 16); }
    !(sum as u16)
}

pub fn set_ipv4_checksum(header: &mut [u8]) {
    let c = ipv4_checksum(header);
    header[10] = (c >> 8) as u8; header[11] = (c & 0xff) as u8;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rewrite_and_csum() {
        let o = "GET / HTTP/1.1\r\nHost: a\r\nX: 1\r\n\r\n";
        let n = rewrite_host(o, "b");
        assert!(n.contains("Host: b") && n.contains("X: 1") && o.contains("Host: a"));
        let mut h = vec![0x45,0,0,20, 0,1,0,0, 64,6, 0,0, 1,1,1,1, 2,2,2,2];
        set_ipv4_checksum(&mut h);
        let mut sum: u32 = 0;
        for c in h.chunks(2) { sum += u16::from_be_bytes([c[0],c[1]]) as u32; }
        while sum>>16 != 0 { sum = (sum & 0xffff)+(sum>>16); }
        assert_eq!(sum as u16, 0xffff);
    }
}
