//! Lab 12-02 — TCP 5-tuple from synthetic frame
//!
//! **WHY:** Network forensics keys flows by proto + endpoints + ports.
//! **HARD MODE:** Extend eth/ip parse with TCP sport/dport.
//! AUTHORIZED FORENSICS / DEFENSE ONLY — synthetic fixtures; no live unauthorized acquisition; no malware samples; no exploit PoCs.

use super::lab_12_01_eth_ip_parse::parse_eth_ipv4;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FiveTuple {
    pub proto: u8,
    pub src_ip: [u8; 4],
    pub src_port: u16,
    pub dst_ip: [u8; 4],
    pub dst_port: u16,
}

pub fn parse_tcp_five_tuple(frame: &[u8]) -> Option<FiveTuple> {
    let eth = parse_eth_ipv4(frame)?;
    if eth.protocol != 6 {
        return None;
    }
    let ihl = (frame[14] & 0x0f) as usize * 4;
    let tcp_off = 14 + ihl;
    if frame.len() < tcp_off + 4 {
        return None;
    }
    let src_port = u16::from_be_bytes([frame[tcp_off], frame[tcp_off + 1]]);
    let dst_port = u16::from_be_bytes([frame[tcp_off + 2], frame[tcp_off + 3]]);
    Some(FiveTuple {
        proto: 6,
        src_ip: eth.src_ip,
        src_port,
        dst_ip: eth.dst_ip,
        dst_port,
    })
}

pub fn build_tcp_fixture(sport: u16, dport: u16) -> Vec<u8> {
    let mut v = super::lab_12_01_eth_ip_parse::build_eth_ipv4_fixture([1, 2, 3, 4], [5, 6, 7, 8], 6);
    v.extend_from_slice(&sport.to_be_bytes());
    v.extend_from_slice(&dport.to_be_bytes());
    v.extend_from_slice(&[0u8; 16]);
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn five_tuple() {
        let f = build_tcp_fixture(12345, 443);
        let t = parse_tcp_five_tuple(&f).unwrap();
        assert_eq!(t.src_port, 12345);
        assert_eq!(t.dst_port, 443);
        assert_eq!(t.src_ip, [1, 2, 3, 4]);
    }
}
