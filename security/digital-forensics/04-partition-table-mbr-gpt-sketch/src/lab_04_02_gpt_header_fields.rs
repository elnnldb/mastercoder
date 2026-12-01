//! Lab 04-02 — GPT header field sketch
//!
//! **WHY:** UEFI GPT headers carry signature, revision, and LBA pointers.
//! **HARD MODE:** Parse EFI PART + revision + my_lba from synthetic header.
//! AUTHORIZED FORENSICS / DEFENSE ONLY — synthetic fixtures; no live unauthorized acquisition; no malware samples; no exploit PoCs.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GptHeader {
    pub signature: [u8; 8],
    pub revision: u32,
    pub header_size: u32,
    pub my_lba: u64,
}

pub fn parse_gpt_header(buf: &[u8]) -> Option<GptHeader> {
    if buf.len() < 32 {
        return None;
    }
    let mut signature = [0u8; 8];
    signature.copy_from_slice(&buf[0..8]);
    if &signature != b"EFI PART" {
        return None;
    }
    let revision = u32::from_le_bytes(buf[8..12].try_into().ok()?);
    let header_size = u32::from_le_bytes(buf[12..16].try_into().ok()?);
    let my_lba = u64::from_le_bytes(buf[24..32].try_into().ok()?);
    Some(GptHeader {
        signature,
        revision,
        header_size,
        my_lba,
    })
}

pub fn build_gpt_fixture(revision: u32, header_size: u32, my_lba: u64) -> Vec<u8> {
    let mut v = b"EFI PART".to_vec();
    v.extend_from_slice(&revision.to_le_bytes());
    v.extend_from_slice(&header_size.to_le_bytes());
    v.extend_from_slice(&0u32.to_le_bytes());
    v.extend_from_slice(&0u32.to_le_bytes());
    v.extend_from_slice(&my_lba.to_le_bytes());
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_fields() {
        let buf = build_gpt_fixture(0x00010000, 92, 1);
        let h = parse_gpt_header(&buf).unwrap();
        assert_eq!(&h.signature, b"EFI PART");
        assert_eq!(h.revision, 0x00010000);
        assert_eq!(h.header_size, 92);
        assert_eq!(h.my_lba, 1);
    }
}
