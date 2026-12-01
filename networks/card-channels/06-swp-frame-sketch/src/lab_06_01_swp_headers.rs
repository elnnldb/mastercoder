//! Lab 06-01 — SWP ACT/CLT header fields (teaching sketch)
//! Failure modes: unknown-type · truncated-header · empty-frame

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SwpFrameType {
    Act,
    Clt,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SwpHeader {
    pub frame_type: SwpFrameType,
    pub flags: u8,
    pub length: u16,
    pub payload: Vec<u8>,
}

/// Teaching layout: [type:1][flags:1][len_be:2][payload:len]
pub fn parse_swp_frame(bytes: &[u8]) -> Result<SwpHeader, &'static str> {
    if bytes.is_empty() {
        return Err("empty-frame");
    }
    if bytes.len() < 4 {
        return Err("truncated-header");
    }
    let frame_type = match bytes[0] {
        0x01 => SwpFrameType::Act,
        0x02 => SwpFrameType::Clt,
        _ => return Err("unknown-type"),
    };
    let flags = bytes[1];
    let length = u16::from_be_bytes([bytes[2], bytes[3]]);
    let need = 4 + length as usize;
    if bytes.len() < need {
        return Err("bad-length");
    }
    if bytes.len() > need {
        return Err("trailing-junk");
    }
    Ok(SwpHeader {
        frame_type,
        flags,
        length,
        payload: bytes[4..need].to_vec(),
    })
}

pub fn encode_swp(frame_type: SwpFrameType, flags: u8, payload: &[u8]) -> Result<Vec<u8>, &'static str> {
    if payload.len() > u16::MAX as usize {
        return Err("bad-length");
    }
    let t = match frame_type {
        SwpFrameType::Act => 0x01u8,
        SwpFrameType::Clt => 0x02u8,
    };
    let mut out = vec![t, flags];
    let len = payload.len() as u16;
    out.extend_from_slice(&len.to_be_bytes());
    out.extend_from_slice(payload);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn act_clt_roundtrip() {
        let raw = encode_swp(SwpFrameType::Act, 0x00, &[0x10, 0x20]).unwrap();
        let h = parse_swp_frame(&raw).unwrap();
        assert_eq!(h.frame_type, SwpFrameType::Act);
        assert_eq!(h.payload, vec![0x10, 0x20]);
        let clt = encode_swp(SwpFrameType::Clt, 0x01, &[]).unwrap();
        assert_eq!(parse_swp_frame(&clt).unwrap().frame_type, SwpFrameType::Clt);
    }

    #[test]
    fn rejects() {
        assert_eq!(parse_swp_frame(&[]), Err("empty-frame"));
        assert_eq!(parse_swp_frame(&[0x01, 0x00]), Err("truncated-header"));
        assert_eq!(parse_swp_frame(&[0xFF, 0x00, 0x00, 0x00]), Err("unknown-type"));
    }
}
