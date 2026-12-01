//! Lab 10-01 — SELECT APDU framing
//!
//! **WHY:** SE apps are selected by AID via ISO 7816 APDU structure.
//! **WORKED EXAMPLE:** build SELECT command APDU from AID bytes.
//! **HARD MODE:** Wipe; rebuild frame from CLA/INS/P1/P2/Lc/Data alone.
//! DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Apdu {
    pub cla: u8,
    pub ins: u8,
    pub p1: u8,
    pub p2: u8,
    pub data: Vec<u8>,
}

impl Apdu {
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = vec![self.cla, self.ins, self.p1, self.p2];
        if !self.data.is_empty() {
            out.push(self.data.len() as u8); // Lc (short form sketch)
            out.extend_from_slice(&self.data);
        }
        out
    }
}

/// ISO 7816 SELECT by AID (synthetic catalog — not an exploit).
pub fn select_by_aid(aid: &[u8]) -> Result<Apdu, &'static str> {
    if aid.is_empty() || aid.len() > 16 {
        return Err("AID length must be 1..=16");
    }
    Ok(Apdu {
        cla: 0x00,
        ins: 0xA4, // SELECT
        p1: 0x04,  // select by name
        p2: 0x00,
        data: aid.to_vec(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn select_frames_aid() {
        let aid = [0xA0, 0x00, 0x00, 0x01];
        let apdu = select_by_aid(&aid).unwrap();
        let bytes = apdu.to_bytes();
        assert_eq!(&bytes[..4], &[0x00, 0xA4, 0x04, 0x00]);
        assert_eq!(bytes[4], 4);
        assert_eq!(&bytes[5..], &aid);
    }

    #[test]
    fn empty_aid_rejected() {
        assert!(select_by_aid(&[]).is_err());
    }
}
