//! Lab 06-02 — NTFS MFT FILE record header fields
//!
//! **WHY:** Sequence, used size, and allocated size sit in the FILE header.
//! **HARD MODE:** Parse LE fields from a synthetic 48-byte header sketch.
//! AUTHORIZED FORENSICS / DEFENSE ONLY — synthetic fixtures; no live unauthorized acquisition; no malware samples; no exploit PoCs.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MftHeader {
    pub magic: [u8; 4],
    pub usa_offset: u16,
    pub usa_count: u16,
    pub lsn: u64,
    pub sequence: u16,
    pub link_count: u16,
    pub attr_offset: u16,
    pub flags: u16,
    pub used: u32,
    pub allocated: u32,
}

pub fn parse_mft_header(buf: &[u8]) -> Option<MftHeader> {
    if buf.len() < 48 || &buf[0..4] != b"FILE" {
        return None;
    }
    let mut magic = [0u8; 4];
    magic.copy_from_slice(&buf[0..4]);
    Some(MftHeader {
        magic,
        usa_offset: u16::from_le_bytes([buf[4], buf[5]]),
        usa_count: u16::from_le_bytes([buf[6], buf[7]]),
        lsn: u64::from_le_bytes(buf[8..16].try_into().ok()?),
        sequence: u16::from_le_bytes([buf[16], buf[17]]),
        link_count: u16::from_le_bytes([buf[18], buf[19]]),
        attr_offset: u16::from_le_bytes([buf[20], buf[21]]),
        flags: u16::from_le_bytes([buf[22], buf[23]]),
        used: u32::from_le_bytes(buf[24..28].try_into().ok()?),
        allocated: u32::from_le_bytes(buf[28..32].try_into().ok()?),
    })
}

pub fn build_mft_fixture(seq: u16, used: u32, allocated: u32, flags: u16) -> Vec<u8> {
    let mut v = b"FILE".to_vec();
    v.extend_from_slice(&48u16.to_le_bytes());
    v.extend_from_slice(&3u16.to_le_bytes());
    v.extend_from_slice(&0u64.to_le_bytes());
    v.extend_from_slice(&seq.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&56u16.to_le_bytes());
    v.extend_from_slice(&flags.to_le_bytes());
    v.extend_from_slice(&used.to_le_bytes());
    v.extend_from_slice(&allocated.to_le_bytes());
    while v.len() < 48 {
        v.push(0);
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fields() {
        let buf = build_mft_fixture(7, 400, 1024, 0x01);
        let h = parse_mft_header(&buf).unwrap();
        assert_eq!(h.sequence, 7);
        assert_eq!(h.used, 400);
        assert_eq!(h.allocated, 1024);
        assert_eq!(h.flags, 0x01);
    }
}
