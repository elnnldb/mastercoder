//! Lab 07-02 — NTP timestamps
//!
//! **WHY:** 64-bit NTP timestamps (seconds + fraction) sit at fixed offsets.
//! **WORKED EXAMPLE:** Parse/encode transmit timestamp from a 48-byte header sketch.
//! **HARD MODE:** Wipe; rebuild offset reads + skew check helper.
//! DEFENSIVE — skew validation only; no amp PoCs.

pub const NTP_HEADER_LEN: usize = 48;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NtpTimestamp {
    pub seconds: u32,
    pub fraction: u32,
}

pub fn parse_timestamp(buf: &[u8]) -> Option<NtpTimestamp> {
    if buf.len() < 8 {
        return None;
    }
    Some(NtpTimestamp {
        seconds: u32::from_be_bytes([buf[0], buf[1], buf[2], buf[3]]),
        fraction: u32::from_be_bytes([buf[4], buf[5], buf[6], buf[7]]),
    })
}

pub fn encode_timestamp(t: &NtpTimestamp) -> [u8; 8] {
    let mut o = [0u8; 8];
    o[0..4].copy_from_slice(&t.seconds.to_be_bytes());
    o[4..8].copy_from_slice(&t.fraction.to_be_bytes());
    o
}

/// Transmit timestamp starts at offset 40 in the 48-byte header.
pub fn parse_transmit(hdr: &[u8]) -> Option<NtpTimestamp> {
    if hdr.len() < NTP_HEADER_LEN {
        return None;
    }
    parse_timestamp(&hdr[40..48])
}

/// Absolute skew in seconds between two NTP second fields (sketch).
pub fn skew_seconds(a: u32, b: u32) -> u32 {
    a.abs_diff(b)
}

pub fn skew_within(a: u32, b: u32, max_secs: u32) -> bool {
    skew_seconds(a, b) <= max_secs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timestamp_roundtrip() {
        let t = NtpTimestamp { seconds: 3_900_000_000, fraction: 0x8000_0000 };
        let b = encode_timestamp(&t);
        assert_eq!(parse_timestamp(&b).unwrap(), t);
    }

    #[test]
    fn transmit_offset() {
        let mut hdr = vec![0u8; 48];
        hdr[40..48].copy_from_slice(&encode_timestamp(&NtpTimestamp { seconds: 100, fraction: 0 }));
        assert_eq!(parse_transmit(&hdr).unwrap().seconds, 100);
    }

    #[test]
    fn skew_check() {
        assert!(skew_within(1000, 1005, 10));
        assert!(!skew_within(1000, 2000, 10));
    }
}
