//! Lab 04-01 — MBR boot signature (0x55AA)
//!
//! **WHY:** Partition triage starts with the classic 512-byte MBR signature.
//! **HARD MODE:** Rebuild signature check at offsets 510–511.
//! AUTHORIZED FORENSICS / DEFENSE ONLY — synthetic fixtures; no live unauthorized acquisition; no malware samples; no exploit PoCs.

pub fn mbr_signature_ok(sector: &[u8]) -> bool {
    sector.len() >= 512 && sector[510] == 0x55 && sector[511] == 0xAA
}

pub fn read_partition_type(sector: &[u8], index: usize) -> Option<u8> {
    if !mbr_signature_ok(sector) || index > 3 {
        return None;
    }
    let off = 446 + index * 16 + 4;
    sector.get(off).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signature_and_type() {
        let mut s = vec![0u8; 512];
        s[510] = 0x55;
        s[511] = 0xAA;
        s[446 + 4] = 0x07;
        assert!(mbr_signature_ok(&s));
        assert_eq!(read_partition_type(&s, 0), Some(0x07));
        s[510] = 0x00;
        assert!(!mbr_signature_ok(&s));
    }
}
