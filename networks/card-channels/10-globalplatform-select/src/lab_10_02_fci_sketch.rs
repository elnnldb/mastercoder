//! Lab 10-02 — SELECT response FCI sketch
//! Failure modes: not-fci · truncated-tlv · bad-sw · empty-fci

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FciSketch {
    pub tag: u8,
    pub value: Vec<u8>,
}

pub fn parse_fci(data: &[u8]) -> Result<FciSketch, &'static str> {
    if data.is_empty() {
        return Err("empty-fci");
    }
    if data.len() < 2 {
        return Err("truncated-tlv");
    }
    let tag = data[0];
    if tag != 0x6F {
        return Err("not-fci");
    }
    let len = data[1] as usize;
    if data.len() < 2 + len {
        return Err("truncated-tlv");
    }
    if data.len() > 2 + len {
        return Err("trailing-junk");
    }
    Ok(FciSketch {
        tag,
        value: data[2..2 + len].to_vec(),
    })
}

pub fn interpret_select_response(rapdu: &[u8]) -> Result<FciSketch, &'static str> {
    if rapdu.len() < 2 {
        return Err("bad-sw");
    }
    let sw1 = rapdu[rapdu.len() - 2];
    let sw2 = rapdu[rapdu.len() - 1];
    if sw1 != 0x90 || sw2 != 0x00 {
        return Err("bad-sw");
    }
    parse_fci(&rapdu[..rapdu.len() - 2])
}

pub fn build_fci_ok(inner: &[u8]) -> Result<Vec<u8>, &'static str> {
    if inner.len() > 255 {
        return Err("truncated-tlv");
    }
    let mut out = vec![0x6F, inner.len() as u8];
    out.extend_from_slice(inner);
    out.extend_from_slice(&[0x90, 0x00]);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fci_ok() {
        let rapdu = build_fci_ok(&[0x84, 0x01, 0xAA]).unwrap();
        let f = interpret_select_response(&rapdu).unwrap();
        assert_eq!(f.tag, 0x6F);
        assert_eq!(f.value, vec![0x84, 0x01, 0xAA]);
    }

    #[test]
    fn rejects() {
        assert_eq!(parse_fci(&[]), Err("empty-fci"));
        assert_eq!(parse_fci(&[0x70, 0x00]), Err("not-fci"));
        assert_eq!(interpret_select_response(&[0x6F, 0x00, 0x6A, 0x82]), Err("bad-sw"));
        assert_eq!(parse_fci(&[0x6F, 0x03, 0x01]), Err("truncated-tlv"));
    }
}
