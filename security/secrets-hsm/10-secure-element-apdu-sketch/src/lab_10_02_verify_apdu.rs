//! Lab 10-02 — VERIFY APDU framing
//!
//! **WHY:** VERIFY presents PIN/passcode to the SE — framing only, no bypass.
//! **WORKED EXAMPLE:** build VERIFY APDU; never log PIN bytes in Display.
//! **HARD MODE:** Wipe; rebuild VERIFY from INS 0x20 catalog alone.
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
            out.push(self.data.len() as u8);
            out.extend_from_slice(&self.data);
        }
        out
    }

    /// Safe summary — never includes PIN/data bytes.
    pub fn summary(&self) -> String {
        format!(
            "CLA={:02X} INS={:02X} P1={:02X} P2={:02X} Lc={}",
            self.cla,
            self.ins,
            self.p1,
            self.p2,
            self.data.len()
        )
    }
}

pub fn verify_pin(pin: &[u8]) -> Result<Apdu, &'static str> {
    if pin.is_empty() || pin.len() > 8 {
        return Err("PIN length must be 1..=8 for this sketch");
    }
    Ok(Apdu {
        cla: 0x00,
        ins: 0x20, // VERIFY
        p1: 0x00,
        p2: 0x00,
        data: pin.to_vec(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verify_frames_without_leaking_in_summary() {
        let apdu = verify_pin(b"1234").unwrap();
        let s = apdu.summary();
        assert!(s.contains("INS=20"));
        assert!(!s.contains("1234"));
        assert_eq!(apdu.to_bytes()[1], 0x20);
    }
}
