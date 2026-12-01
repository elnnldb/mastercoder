//! Lab 08-01 — IPv4 header checksum
//!
//! **WHY:** After rewrite, IPv4 header checksum must be repaired.
//! **WORKED EXAMPLE:** Ones' complement sum over header words.
//! **HARD MODE:** Wipe; rebuild `ipv4_checksum` / `set_ipv4_checksum`.
//! AUTHORIZED LAB ONLY — RFC 791.

pub fn ones_complement_sum(data: &[u8]) -> u16 {
    let mut sum: u32 = 0;
    let mut chunks = data.chunks_exact(2);
    for c in chunks.by_ref() {
        sum += u16::from_be_bytes([c[0], c[1]]) as u32;
    }
    if let Some(&b) = chunks.remainder().first() {
        sum += (b as u32) << 8;
    }
    while sum >> 16 != 0 {
        sum = (sum & 0xffff) + (sum >> 16);
    }
    !(sum as u16)
}

pub fn ipv4_header_checksum(header: &[u8]) -> u16 {
    let mut tmp = header.to_vec();
    if tmp.len() >= 12 {
        tmp[10] = 0;
        tmp[11] = 0;
    }
    ones_complement_sum(&tmp)
}

pub fn set_ipv4_checksum(header: &mut [u8]) {
    let c = ipv4_header_checksum(header);
    header[10] = (c >> 8) as u8;
    header[11] = (c & 0xff) as u8;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checksum_zero_when_valid() {
        // Classic example-ish minimal header with computed checksum
        let mut h = vec![
            0x45, 0x00, 0x00, 0x14, 0x00, 0x01, 0x00, 0x00, 0x40, 0x06, 0x00, 0x00, 0x0a, 0x00,
            0x00, 0x01, 0x0a, 0x00, 0x00, 0x02,
        ];
        set_ipv4_checksum(&mut h);
        // verifying: checksum field included → sum folds to 0xffff → ! = 0
        assert_eq!(ones_complement_sum(&h), 0);
    }
}
