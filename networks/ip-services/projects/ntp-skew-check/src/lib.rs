//! NTP LI/VN/mode + transmit timestamp skew gate.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NtpHeader { pub li: u8, pub vn: u8, pub mode: u8, pub tx: u64 }

pub fn parse(b: &[u8]) -> Result<NtpHeader, &'static str> {
    if b.len() < 48 { return Err("trunc"); }
    let li = b[0] >> 6;
    let vn = (b[0] >> 3) & 0x07;
    let mode = b[0] & 0x07;
    let mut ts = [0u8; 8];
    ts.copy_from_slice(&b[40..48]);
    Ok(NtpHeader { li, vn, mode, tx: u64::from_be_bytes(ts) })
}

pub fn skew_within(local: u64, peer_tx: u64, max_skew: u64) -> Result<(), &'static str> {
    if local.abs_diff(peer_tx) > max_skew { Err("skew") } else { Ok(()) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parse_and_skew() {
        let mut b = [0u8; 48];
        b[0] = (0 << 6) | (4 << 3) | 4; // vn=4 mode=4
        b[40..48].copy_from_slice(&1000u64.to_be_bytes());
        let h = parse(&b).unwrap();
        assert_eq!(h.vn, 4);
        assert!(skew_within(1005, h.tx, 10).is_ok());
        assert_eq!(skew_within(2000, h.tx, 10), Err("skew"));
        assert_eq!(parse(&[0u8; 10]), Err("trunc"));
    }
}
