//! Lab 07-01 — ext inode mode and size fields
//!
//! **WHY:** Inode mode/size are the first triage fields for ext fixtures.
//! **HARD MODE:** Parse mode + size_lo from synthetic inode sketch.
//! AUTHORIZED FORENSICS / DEFENSE ONLY — synthetic fixtures; no live unauthorized acquisition; no malware samples; no exploit PoCs.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InodeSketch {
    pub mode: u16,
    pub uid: u16,
    pub size_lo: u32,
    pub gid: u16,
    pub links: u16,
}

pub fn parse_inode_mode_size(buf: &[u8]) -> Option<InodeSketch> {
    if buf.len() < 20 {
        return None;
    }
    Some(InodeSketch {
        mode: u16::from_le_bytes([buf[0], buf[1]]),
        uid: u16::from_le_bytes([buf[2], buf[3]]),
        size_lo: u32::from_le_bytes(buf[4..8].try_into().ok()?),
        gid: u16::from_le_bytes([buf[16], buf[17]]),
        links: u16::from_le_bytes([buf[18], buf[19]]),
    })
}

pub fn is_regular_file(mode: u16) -> bool {
    (mode & 0xF000) == 0x8000
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mode_size() {
        let mut buf = vec![0u8; 20];
        buf[0..2].copy_from_slice(&0x81A4u16.to_le_bytes());
        buf[4..8].copy_from_slice(&4096u32.to_le_bytes());
        buf[18..20].copy_from_slice(&1u16.to_le_bytes());
        let i = parse_inode_mode_size(&buf).unwrap();
        assert!(is_regular_file(i.mode));
        assert_eq!(i.size_lo, 4096);
        assert_eq!(i.links, 1);
    }
}
