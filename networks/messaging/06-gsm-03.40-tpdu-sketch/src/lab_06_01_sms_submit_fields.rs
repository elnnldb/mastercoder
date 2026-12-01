//! Lab 06-01 — SMS-SUBMIT TPDU fields sketch
//!
//! **WHY:** GSM 03.40 / 3GPP TS 23.040 SMS-SUBMIT carries MTI, DA, DCS, UD.
//! **WORKED EXAMPLE:** Parse a minimal synthetic TPDU layout.
//! **HARD MODE:** Wipe; rebuild field reader.
//!
//! Layout sketch (lab): `[mti][da_len][da..][dcs][ud_len][ud..]`

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SmsSubmit {
    pub mti: u8,
    pub destination_addr: Vec<u8>,
    pub dcs: u8,
    pub user_data: Vec<u8>,
}

pub fn parse_sms_submit(buf: &[u8]) -> Option<SmsSubmit> {
    if buf.is_empty() {
        return None;
    }
    let mti = buf[0] & 0x03;
    if mti != 0x01 {
        // SMS-SUBMIT MTI = 01
        return None;
    }
    if buf.len() < 2 {
        return None;
    }
    let da_len = buf[1] as usize;
    let da_start = 2;
    let da_end = da_start + da_len;
    if da_end >= buf.len() {
        return None;
    }
    let dcs = buf[da_end];
    let ud_len_idx = da_end + 1;
    if ud_len_idx >= buf.len() {
        return None;
    }
    let ud_len = buf[ud_len_idx] as usize;
    let ud_start = ud_len_idx + 1;
    if ud_start + ud_len > buf.len() {
        return None;
    }
    Some(SmsSubmit {
        mti,
        destination_addr: buf[da_start..da_end].to_vec(),
        dcs,
        user_data: buf[ud_start..ud_start + ud_len].to_vec(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_submit() {
        let mut buf = vec![0x01, 0x02, 0x91, 0x44, 0x00, 0x04];
        buf.extend_from_slice(b"ping");
        let s = parse_sms_submit(&buf).unwrap();
        assert_eq!(s.mti, 0x01);
        assert_eq!(s.destination_addr, vec![0x91, 0x44]);
        assert_eq!(s.dcs, 0x00);
        assert_eq!(s.user_data, b"ping");
    }

    #[test]
    fn rejects_wrong_mti() {
        assert!(parse_sms_submit(&[0x00, 0x00]).is_none());
    }
}
