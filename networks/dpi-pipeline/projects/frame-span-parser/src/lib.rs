//! Frame span parser capstone — AUTHORIZED LAB ONLY.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error { Truncated, BadIpv4 }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spans {
    pub eth_payload: usize,
    pub ip_header_end: usize,
    pub protocol: u8,
}

pub fn parse(frame: &[u8]) -> Result<Spans, Error> {
    if frame.len() < 34 { return Err(Error::Truncated); }
    if u16::from_be_bytes([frame[12], frame[13]]) != 0x0800 { return Err(Error::BadIpv4); }
    let ihl = frame[14] & 0x0f;
    if frame[14] >> 4 != 4 || ihl < 5 { return Err(Error::BadIpv4); }
    let ip_header_end = 14 + (ihl as usize) * 4;
    if frame.len() < ip_header_end { return Err(Error::Truncated); }
    Ok(Spans { eth_payload: 14, ip_header_end, protocol: frame[14 + 9] })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ok_and_truncated() {
        let mut f = vec![0u8; 54];
        f[12]=0x08; f[13]=0x00; f[14]=0x45; f[23]=6;
        let s = parse(&f).unwrap();
        assert_eq!(s.ip_header_end, 34);
        assert_eq!(s.protocol, 6);
        assert!(parse(&f[..20]).is_err());
    }
}
