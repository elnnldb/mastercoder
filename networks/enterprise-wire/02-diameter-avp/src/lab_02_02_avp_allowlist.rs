//! Lab 02-02 — Diameter AVP code allowlist
//!
//! **WHY:** Unknown AVPs on auth paths are a common policy bypass vector.
//! **WORKED EXAMPLE:** Reject if any AVP code ∉ allowlist after parse walk.
//! **HARD MODE:** Wipe; rebuild `walk_avp_codes`.
//! DEFENSIVE / AUTHORIZED LAB ONLY.

pub fn avp_allowed(code: u32, allow: &[u32]) -> bool {
    allow.iter().any(|c| *c == code)
}

pub fn walk_avp_codes(buf: &[u8], allow: &[u32], max_avps: usize) -> Result<(), &'static str> {
    let mut off = 0usize;
    let mut count = 0usize;
    while off < buf.len() {
        if count >= max_avps {
            return Err("too-many-avps");
        }
        if off + 8 > buf.len() {
            return Err("truncated");
        }
        let code = u32::from_be_bytes([
            buf[off],
            buf[off + 1],
            buf[off + 2],
            buf[off + 3],
        ]);
        let length = u32::from_be_bytes([0, buf[off + 5], buf[off + 6], buf[off + 7]]) as usize;
        if length < 8 || off + length > buf.len() {
            return Err("bad-length");
        }
        if !avp_allowed(code, allow) {
            return Err("denied-avp");
        }
        let pad = (4 - (length % 4)) % 4;
        off += length + pad;
        count += 1;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_known() {
        let avp = [0, 0, 1, 4, 0, 0, 0, 8]; // code 260 (0x104)
        assert!(walk_avp_codes(&avp, &[260, 296], 4).is_ok());
    }

    #[test]
    fn denies_unknown() {
        let avp = [0, 0, 3, 231, 0, 0, 0, 8]; // code 999
        assert_eq!(walk_avp_codes(&avp, &[260], 4), Err("denied-avp"));
    }
}
