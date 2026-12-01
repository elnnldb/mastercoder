//! Lab 07-02 — USSD string + DCS sketch
//!
//! **WHY:** USSD strings carry a data coding scheme like SMS.
//! **WORKED EXAMPLE:** Validate USSD pattern + DCS.
//! **HARD MODE:** Wipe; rebuild. Synthetic only.

pub fn is_ussd_service_code(s: &str) -> bool {
    s.starts_with('*') && s.ends_with('#') && s.len() >= 3
}

pub fn ussd_dcs_ok(dcs: u8) -> bool {
    matches!(dcs, 0x0F | 0x48 | 0x00)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_star_hash() {
        assert!(is_ussd_service_code("*123#"));
        assert!(!is_ussd_service_code("123"));
        assert!(!is_ussd_service_code("*"));
    }

    #[test]
    fn dcs_whitelist() {
        assert!(ussd_dcs_ok(0x0F));
        assert!(ussd_dcs_ok(0x48));
        assert!(!ussd_dcs_ok(0xFF));
    }
}
