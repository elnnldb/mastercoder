//! Lab 03-02 — E01-like header field sketch (not a full E01 codec)
//!
//! **WHY:** Recognize Expert Witness / E01 *header fields* on fixtures.
//! **HARD MODE:** Parse magic + case/evidence/notes length-prefixed sketch.
//! AUTHORIZED FORENSICS / DEFENSE ONLY — synthetic fixtures; no live unauthorized acquisition; no malware samples; no exploit PoCs.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct E01HeaderSketch {
    pub magic: [u8; 8],
    pub case_number: String,
    pub evidence_number: String,
    pub description: String,
}

pub const E01_MAGIC: [u8; 8] = [b'E', b'V', b'F', 0x09, 0x0d, 0x0a, 0xff, 0x00];

/// Synthetic layout: 8 magic + u16 case_len + case + u16 evid_len + evid + u16 desc_len + desc
pub fn parse_e01_header_sketch(buf: &[u8]) -> Option<E01HeaderSketch> {
    if buf.len() < 8 {
        return None;
    }
    let mut magic = [0u8; 8];
    magic.copy_from_slice(&buf[..8]);
    if magic != E01_MAGIC {
        return None;
    }
    let mut i = 8;
    let case_number = read_lp_str(buf, &mut i)?;
    let evidence_number = read_lp_str(buf, &mut i)?;
    let description = read_lp_str(buf, &mut i)?;
    Some(E01HeaderSketch {
        magic,
        case_number,
        evidence_number,
        description,
    })
}

fn read_lp_str(buf: &[u8], i: &mut usize) -> Option<String> {
    if *i + 2 > buf.len() {
        return None;
    }
    let n = u16::from_le_bytes([buf[*i], buf[*i + 1]]) as usize;
    *i += 2;
    if *i + n > buf.len() {
        return None;
    }
    let s = std::str::from_utf8(&buf[*i..*i + n]).ok()?.to_string();
    *i += n;
    Some(s)
}

pub fn build_e01_fixture(case: &str, evid: &str, desc: &str) -> Vec<u8> {
    let mut v = E01_MAGIC.to_vec();
    for s in [case, evid, desc] {
        let b = s.as_bytes();
        v.extend_from_slice(&(b.len() as u16).to_le_bytes());
        v.extend_from_slice(b);
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_fields() {
        let buf = build_e01_fixture("C1", "E1", "seized laptop");
        let h = parse_e01_header_sketch(&buf).unwrap();
        assert_eq!(h.case_number, "C1");
        assert_eq!(h.evidence_number, "E1");
        assert_eq!(h.description, "seized laptop");
    }

    #[test]
    fn bad_magic() {
        let mut buf = build_e01_fixture("C", "E", "d");
        buf[0] = b'X';
        assert!(parse_e01_header_sketch(&buf).is_none());
    }
}
