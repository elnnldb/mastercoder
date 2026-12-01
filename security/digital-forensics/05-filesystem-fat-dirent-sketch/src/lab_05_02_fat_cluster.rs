//! Lab 05-02 — FAT starting cluster from dirent
//!
//! **WHY:** Cluster high/low words locate file data on FAT16/32 sketches.
//! **HARD MODE:** Rebuild u16 LE cluster assembly from offsets 26 and 20.
//! AUTHORIZED FORENSICS / DEFENSE ONLY — synthetic fixtures; no live unauthorized acquisition; no malware samples; no exploit PoCs.

pub fn fat_start_cluster(dirent: &[u8]) -> Option<u32> {
    if dirent.len() < 32 {
        return None;
    }
    let low = u16::from_le_bytes([dirent[26], dirent[27]]) as u32;
    let high = u16::from_le_bytes([dirent[20], dirent[21]]) as u32;
    Some((high << 16) | low)
}

pub fn fat_file_size(dirent: &[u8]) -> Option<u32> {
    if dirent.len() < 32 {
        return None;
    }
    Some(u32::from_le_bytes([dirent[28], dirent[29], dirent[30], dirent[31]]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cluster_and_size() {
        let mut d = vec![0u8; 32];
        d[26] = 0x02;
        d[27] = 0x00;
        d[20] = 0x01;
        d[21] = 0x00;
        d[28..32].copy_from_slice(&100u32.to_le_bytes());
        assert_eq!(fat_start_cluster(&d), Some(0x0001_0002));
        assert_eq!(fat_file_size(&d), Some(100));
    }
}
