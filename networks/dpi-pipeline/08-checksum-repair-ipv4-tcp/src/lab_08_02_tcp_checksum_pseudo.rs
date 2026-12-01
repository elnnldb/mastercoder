//! Lab 08-02 — TCP checksum with pseudo-header
//!
//! **WHY:** TCP checksum covers pseudo-header + segment after rewrites.
//! **WORKED EXAMPLE:** Build pseudo-header then ones' complement.
//! **HARD MODE:** Wipe; rebuild `tcp_checksum`.
//! AUTHORIZED LAB ONLY — RFC 793.

use crate::lab_08_01_ipv4_header_checksum::ones_complement_sum;

pub fn tcp_checksum(src: [u8; 4], dst: [u8; 4], tcp_segment: &[u8]) -> u16 {
    let mut buf = Vec::with_capacity(12 + tcp_segment.len());
    buf.extend_from_slice(&src);
    buf.extend_from_slice(&dst);
    buf.push(0);
    buf.push(6); // TCP
    let len = tcp_segment.len() as u16;
    buf.extend_from_slice(&len.to_be_bytes());
    // TCP segment with checksum zeroed at offset 16..18
    let mut seg = tcp_segment.to_vec();
    if seg.len() >= 18 {
        seg[16] = 0;
        seg[17] = 0;
    }
    buf.extend_from_slice(&seg);
    ones_complement_sum(&buf)
}

pub fn set_tcp_checksum(src: [u8; 4], dst: [u8; 4], tcp_segment: &mut [u8]) {
    let c = tcp_checksum(src, dst, tcp_segment);
    if tcp_segment.len() >= 18 {
        tcp_segment[16] = (c >> 8) as u8;
        tcp_segment[17] = (c & 0xff) as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_verify_fold() {
        let src = [10, 0, 0, 1];
        let dst = [10, 0, 0, 2];
        // minimal 20-byte TCP header
        let mut seg = vec![0u8; 20];
        seg[0] = 0x04;
        seg[1] = 0xd2; // sport 1234
        seg[2] = 0x00;
        seg[3] = 0x50; // dport 80
        set_tcp_checksum(src, dst, &mut seg);
        // Recompute over segment with checksum present via helper zeroing
        let c2 = tcp_checksum(src, dst, &seg);
        assert_eq!(seg[16], (c2 >> 8) as u8);
        assert_eq!(seg[17], (c2 & 0xff) as u8);
    }
}
