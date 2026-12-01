//! Lab 09-02 — Footer bound + size cap for carve
//!
//! **WHY:** Carves need an end marker or a max size to avoid runaway slices.
//! **HARD MODE:** Slice from header to footer or cap.
//! AUTHORIZED FORENSICS / DEFENSE ONLY — synthetic fixtures; no live unauthorized acquisition; no malware samples; no exploit PoCs.

use super::lab_09_01_header_magic_bound::find_header;

pub fn carve(hay: &[u8], header: &[u8], footer: &[u8], max_size: usize) -> Option<Vec<u8>> {
    let start = find_header(hay, header)?;
    let search = &hay[start..];
    let end_rel = if footer.is_empty() {
        None
    } else {
        search
            .windows(footer.len())
            .position(|w| w == footer)
            .map(|p| p + footer.len())
    };
    let len = match end_rel {
        Some(e) => e.min(max_size),
        None => search.len().min(max_size),
    };
    if len < header.len() {
        return None;
    }
    Some(search[..len].to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn footer_and_cap() {
        let blob = b"xxHEADERDATAFOOTERzzz";
        let c = carve(blob, b"HEADER", b"FOOTER", 1024).unwrap();
        assert_eq!(c, b"HEADERDATAFOOTER");
        let capped = carve(blob, b"HEADER", b"", 6).unwrap();
        assert_eq!(capped, b"HEADER");
    }
}
