//! Lab 10-02 — BER length + GET PDU sketch
//!
//! **WHY:** SNMP PDUs are BER SEQUENCEs; GetRequest-PDU tag is context-specific.
//! **WORKED EXAMPLE:** Short-form definite length + GetRequest tag gate.
//! **HARD MODE:** Wipe; rebuild length decode + PDU type check.
//! DEFENSIVE — no write/set exploits.

pub const TAG_SEQUENCE: u8 = 0x30;
pub const TAG_GET_REQUEST: u8 = 0xa0; // context-specific constructed 0

pub fn parse_ber_length(buf: &[u8]) -> Option<(usize, usize)> {
    // returns (length, bytes_consumed_for_length_field)
    if buf.is_empty() {
        return None;
    }
    let b0 = buf[0];
    if b0 & 0x80 == 0 {
        return Some((b0 as usize, 1));
    }
    let n = (b0 & 0x7f) as usize;
    if n == 0 || n > 2 || buf.len() < 1 + n {
        return None; // reject indefinite / huge in this sketch
    }
    let mut len = 0usize;
    for i in 0..n {
        len = (len << 8) | (buf[1 + i] as usize);
    }
    Some((len, 1 + n))
}

pub fn encode_ber_length(len: usize) -> Option<Vec<u8>> {
    if len <= 127 {
        return Some(vec![len as u8]);
    }
    if len <= 0xff {
        return Some(vec![0x81, len as u8]);
    }
    if len <= 0xffff {
        return Some(vec![0x82, (len >> 8) as u8, (len & 0xff) as u8]);
    }
    None
}

pub fn is_get_request_pdu(tag: u8) -> bool {
    tag == TAG_GET_REQUEST
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_length() {
        assert_eq!(parse_ber_length(&[0x05]).unwrap(), (5, 1));
        assert_eq!(encode_ber_length(5).unwrap(), vec![0x05]);
    }

    #[test]
    fn long_form_one_byte() {
        assert_eq!(parse_ber_length(&[0x81, 0x80]).unwrap(), (128, 2));
    }

    #[test]
    fn get_tag() {
        assert!(is_get_request_pdu(0xa0));
        assert!(!is_get_request_pdu(TAG_SEQUENCE));
    }
}
