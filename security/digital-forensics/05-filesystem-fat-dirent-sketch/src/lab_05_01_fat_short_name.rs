//! Lab 05-01 — FAT 8.3 short name from directory entry
//!
//! **WHY:** Classic FAT dirents store padded short names in 11 bytes.
//! **HARD MODE:** Rebuild 8.3 decode from 32-byte dirent fixture.
//! AUTHORIZED FORENSICS / DEFENSE ONLY — synthetic fixtures; no live unauthorized acquisition; no malware samples; no exploit PoCs.

pub fn fat_short_name(dirent: &[u8]) -> Option<String> {
    if dirent.len() < 11 {
        return None;
    }
    if dirent[0] == 0x00 || dirent[0] == 0xE5 {
        return None;
    }
    let name = std::str::from_utf8(&dirent[0..8]).ok()?.trim_end();
    let ext = std::str::from_utf8(&dirent[8..11]).ok()?.trim_end();
    if ext.is_empty() {
        Some(name.to_string())
    } else {
        Some(format!("{name}.{ext}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_83() {
        let mut d = vec![b' '; 32];
        d[0..8].copy_from_slice(b"README  ");
        d[8..11].copy_from_slice(b"TXT");
        assert_eq!(fat_short_name(&d).as_deref(), Some("README.TXT"));
    }

    #[test]
    fn deleted_none() {
        let mut d = vec![b' '; 32];
        d[0] = 0xE5;
        assert!(fat_short_name(&d).is_none());
    }
}
