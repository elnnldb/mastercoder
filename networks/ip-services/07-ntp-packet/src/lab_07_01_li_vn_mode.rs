//! Lab 07-01 — LI / VN / mode
//!
//! **WHY:** First byte packs leap indicator, version, and mode.
//! **WORKED EXAMPLE:** Decode client mode-3 VN=4 from golden.
//! **HARD MODE:** Wipe; rebuild bitfield helpers.
//! DEFENSIVE — no amplification recipes.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NtpLiVnMode {
    pub li: u8,   // 0..3
    pub vn: u8,   // version
    pub mode: u8, // 1..7; 3=client, 4=server
}

pub fn parse_li_vn_mode(b0: u8) -> NtpLiVnMode {
    NtpLiVnMode {
        li: (b0 >> 6) & 0x3,
        vn: (b0 >> 3) & 0x7,
        mode: b0 & 0x7,
    }
}

pub fn encode_li_vn_mode(f: &NtpLiVnMode) -> u8 {
    ((f.li & 0x3) << 6) | ((f.vn & 0x7) << 3) | (f.mode & 0x7)
}

pub fn is_client(f: &NtpLiVnMode) -> bool {
    f.mode == 3
}

pub fn is_server(f: &NtpLiVnMode) -> bool {
    f.mode == 4
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn client_v4_golden() {
        // LI=0 VN=4 mode=3 => 0x23
        let f = parse_li_vn_mode(0x23);
        assert_eq!(f.vn, 4);
        assert!(is_client(&f));
        assert_eq!(encode_li_vn_mode(&f), 0x23);
    }

    #[test]
    fn server_v4() {
        let f = NtpLiVnMode { li: 0, vn: 4, mode: 4 };
        assert!(is_server(&f));
        assert_eq!(encode_li_vn_mode(&f), 0x24);
    }
}
