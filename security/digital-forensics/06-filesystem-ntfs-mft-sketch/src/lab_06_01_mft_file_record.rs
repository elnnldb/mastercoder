//! Lab 06-01 — NTFS FILE record magic
//!
//! **WHY:** MFT records begin with "FILE" (or "BAAD" for bad).
//! **HARD MODE:** Detect FILE magic on synthetic MFT fixture.
//! AUTHORIZED FORENSICS / DEFENSE ONLY — synthetic fixtures; no live unauthorized acquisition; no malware samples; no exploit PoCs.

pub fn is_file_record(buf: &[u8]) -> bool {
    buf.len() >= 4 && &buf[0..4] == b"FILE"
}

pub fn is_bad_record(buf: &[u8]) -> bool {
    buf.len() >= 4 && &buf[0..4] == b"BAAD"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn magic() {
        assert!(is_file_record(b"FILE........"));
        assert!(is_bad_record(b"BAAD........"));
        assert!(!is_file_record(b"XXXX"));
    }
}
