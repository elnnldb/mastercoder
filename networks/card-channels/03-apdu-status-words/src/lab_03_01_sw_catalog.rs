//! Lab 03-01 — SW1SW2 catalog
//! Failure modes: unknown-sw · truncated-sw · empty-rapdu

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SwClass {
    Ok,
    MoreData,
    Warning,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatusWord {
    pub sw1: u8,
    pub sw2: u8,
}

impl StatusWord {
    pub fn from_u16(v: u16) -> Self {
        Self {
            sw1: (v >> 8) as u8,
            sw2: (v & 0xFF) as u8,
        }
    }

    pub fn as_u16(self) -> u16 {
        ((self.sw1 as u16) << 8) | self.sw2 as u16
    }
}

pub const SW_OK: u16 = 0x9000;
pub const SW_MORE_DATA_MASK: u8 = 0x61;
pub const SW_FILE_NOT_FOUND: u16 = 0x6A82;
pub const SW_SECURITY_NOT_SATISFIED: u16 = 0x6982;
pub const SW_WRONG_LENGTH: u16 = 0x6700;
pub const SW_INS_NOT_SUPPORTED: u16 = 0x6D00;
pub const SW_CLA_NOT_SUPPORTED: u16 = 0x6E00;
pub const SW_WRONG_P1P2: u16 = 0x6A86;
pub const SW_CONDITIONS_NOT_SATISFIED: u16 = 0x6985;
pub const SW_AUTH_BLOCKED: u16 = 0x6983;

pub fn classify(sw: StatusWord) -> SwClass {
    match (sw.sw1, sw.sw2) {
        (0x90, 0x00) => SwClass::Ok,
        (0x61, _) => SwClass::MoreData,
        (0x62, _) | (0x63, _) => SwClass::Warning,
        _ => SwClass::Error,
    }
}

pub fn name(sw: StatusWord) -> &'static str {
    match sw.as_u16() {
        SW_OK => "ok",
        SW_FILE_NOT_FOUND => "file-not-found",
        SW_SECURITY_NOT_SATISFIED => "security-not-satisfied",
        SW_WRONG_LENGTH => "wrong-length",
        SW_INS_NOT_SUPPORTED => "ins-not-supported",
        SW_CLA_NOT_SUPPORTED => "cla-not-supported",
        SW_WRONG_P1P2 => "wrong-p1p2",
        SW_CONDITIONS_NOT_SATISFIED => "conditions-not-satisfied",
        SW_AUTH_BLOCKED => "auth-blocked",
        v if (v >> 8) == 0x61 => "more-data",
        _ => "unknown-sw",
    }
}

pub fn parse_tail(rapdu: &[u8]) -> Result<(Vec<u8>, StatusWord), &'static str> {
    if rapdu.is_empty() {
        return Err("empty-rapdu");
    }
    if rapdu.len() < 2 {
        return Err("truncated-sw");
    }
    let sw = StatusWord {
        sw1: rapdu[rapdu.len() - 2],
        sw2: rapdu[rapdu.len() - 1],
    };
    let data = rapdu[..rapdu.len() - 2].to_vec();
    Ok((data, sw))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog() {
        assert_eq!(classify(StatusWord::from_u16(0x9000)), SwClass::Ok);
        assert_eq!(classify(StatusWord::from_u16(0x6105)), SwClass::MoreData);
        assert_eq!(classify(StatusWord::from_u16(0x6A82)), SwClass::Error);
        assert_eq!(name(StatusWord::from_u16(0x6982)), "security-not-satisfied");
        assert_eq!(name(StatusWord::from_u16(0x6A82)), "file-not-found");
    }

    #[test]
    fn parse_rapdu() {
        let (d, sw) = parse_tail(&[0xDE, 0xAD, 0x90, 0x00]).unwrap();
        assert_eq!(d, vec![0xDE, 0xAD]);
        assert_eq!(sw.as_u16(), 0x9000);
        assert_eq!(parse_tail(&[0x90]), Err("truncated-sw"));
        assert_eq!(parse_tail(&[]), Err("empty-rapdu"));
    }
}
