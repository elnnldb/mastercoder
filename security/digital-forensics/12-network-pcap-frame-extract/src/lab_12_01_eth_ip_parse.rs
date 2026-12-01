//! Lab 12-01 — Ethernet + IPv4 field parse from synthetic frame
//!
//! **WHY:** PCAP triage starts with L2/L3 header fields.
//! **HARD MODE:** Parse dst/src MAC + IPv4 src/dst from fixture bytes.
//! AUTHORIZED FORENSICS / DEFENSE ONLY — synthetic fixtures; no live unauthorized acquisition; no malware samples; no exploit PoCs.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EthIp {
    pub dst_mac: [u8; 6],
    pub src_mac: [u8; 6],
    pub ethertype: u16,
    pub src_ip: [u8; 4],
    pub dst_ip: [u8; 4],
    pub protocol: u8,
}

pub fn parse_eth_ipv4(frame: &[u8]) -> Option<EthIp> {
    if frame.len() < 34 {
        return None;
    }
    let mut dst_mac = [0u8; 6];
    let mut src_mac = [0u8; 6];
    dst_mac.copy_from_slice(&frame[0..6]);
    src_mac.copy_from_slice(&frame[6..12]);
    let ethertype = u16::from_be_bytes([frame[12], frame[13]]);
    if ethertype != 0x0800 {
        return None;
    }
    let ip = &frame[14..];
    if (ip[0] >> 4) != 4 {
        return None;
    }
    let mut src_ip = [0u8; 4];
    let mut dst_ip = [0u8; 4];
    src_ip.copy_from_slice(&ip[12..16]);
    dst_ip.copy_from_slice(&ip[16..20]);
    Some(EthIp {
        dst_mac,
        src_mac,
        ethertype,
        src_ip,
        dst_ip,
        protocol: ip[9],
    })
}

pub fn build_eth_ipv4_fixture(src: [u8; 4], dst: [u8; 4], proto: u8) -> Vec<u8> {
    let mut v = vec![0u8; 34];
    v[0..6].copy_from_slice(&[0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff]);
    v[6..12].copy_from_slice(&[0x11, 0x22, 0x33, 0x44, 0x55, 0x66]);
    v[12] = 0x08;
    v[13] = 0x00;
    v[14] = 0x45;
    v[23] = proto;
    v[26..30].copy_from_slice(&src);
    v[30..34].copy_from_slice(&dst);
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses() {
        let f = build_eth_ipv4_fixture([10, 0, 0, 1], [10, 0, 0, 2], 6);
        let p = parse_eth_ipv4(&f).unwrap();
        assert_eq!(p.src_ip, [10, 0, 0, 1]);
        assert_eq!(p.dst_ip, [10, 0, 0, 2]);
        assert_eq!(p.protocol, 6);
    }
}
