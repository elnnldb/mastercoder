//! Lab 13-02 — Golden TLV vectors
//!
//! **WHY:** ASN.1 golden bytes catch DER/BER regressions.
//! **WORKED EXAMPLE:** INT 5 and SEQ of two INTs.
//! **HARD MODE:** Rebuild parser against fixed vectors.

#[derive(Debug, PartialEq, Eq)]
pub struct Tlv { pub tag: u8, pub value: Vec<u8> }

pub fn parse_tlv(buf: &[u8]) -> Option<(Tlv, usize)> {
    if buf.len() < 2 { return None; }
    let tag = buf[0];
    let len = buf[1] as usize;
    if buf[1] & 0x80 != 0 { return None; } // short form only in golden lab
    if buf.len() < 2 + len { return None; }
    Some((Tlv { tag, value: buf[2..2+len].to_vec() }, 2 + len))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn golden_int() {
        let (t, n) = parse_tlv(&[0x02, 0x01, 0x05]).unwrap();
        assert_eq!(t, Tlv { tag: 0x02, value: vec![0x05] });
        assert_eq!(n, 3);
    }
    #[test]
    fn golden_seq() {
        let buf = [0x30, 0x06, 0x02, 0x01, 0x01, 0x02, 0x01, 0x02];
        let (t, _) = parse_tlv(&buf).unwrap();
        assert_eq!(t.tag, 0x30);
        assert_eq!(t.value.len(), 6);
    }
}
