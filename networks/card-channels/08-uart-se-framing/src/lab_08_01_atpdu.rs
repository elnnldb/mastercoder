//! Lab 08-01 — UART length-prefixed ATPDU
//! Failure modes: truncated-atpdu · bad-len · empty-apdu

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Atpdu {
    pub apdu: Vec<u8>,
}

pub fn encode_atpdu(apdu: &[u8]) -> Result<Vec<u8>, &'static str> {
    if apdu.is_empty() {
        return Err("empty-apdu");
    }
    if apdu.len() > u16::MAX as usize {
        return Err("bad-len");
    }
    let mut out = (apdu.len() as u16).to_be_bytes().to_vec();
    out.extend_from_slice(apdu);
    Ok(out)
}

pub fn decode_atpdu(bytes: &[u8]) -> Result<Atpdu, &'static str> {
    if bytes.len() < 2 {
        return Err("truncated-atpdu");
    }
    let len = u16::from_be_bytes([bytes[0], bytes[1]]) as usize;
    if len == 0 {
        return Err("empty-apdu");
    }
    if bytes.len() < 2 + len {
        return Err("bad-len");
    }
    if bytes.len() > 2 + len {
        return Err("trailing-junk");
    }
    Ok(Atpdu {
        apdu: bytes[2..2 + len].to_vec(),
    })
}

pub fn peek_len(bytes: &[u8]) -> Result<usize, &'static str> {
    if bytes.len() < 2 {
        return Err("truncated-atpdu");
    }
    Ok(u16::from_be_bytes([bytes[0], bytes[1]]) as usize)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let raw = encode_atpdu(&[0x00, 0xA4, 0x04, 0x00]).unwrap();
        assert_eq!(peek_len(&raw).unwrap(), 4);
        let d = decode_atpdu(&raw).unwrap();
        assert_eq!(d.apdu, vec![0x00, 0xA4, 0x04, 0x00]);
    }

    #[test]
    fn rejects() {
        assert_eq!(encode_atpdu(&[]), Err("empty-apdu"));
        assert_eq!(decode_atpdu(&[0x00]), Err("truncated-atpdu"));
        assert_eq!(decode_atpdu(&[0x00, 0x03, 0x01]), Err("bad-len"));
        assert_eq!(decode_atpdu(&[0x00, 0x00]), Err("empty-apdu"));
    }
}
