//! Lab 07-01 — SPI SE transaction framing
//! Failure modes: cs-not-asserted · bad-opcode · payload-mismatch

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpiTxn {
    pub cs_asserted: bool,
    pub opcode: u8,
    pub payload: Vec<u8>,
    pub with_lrc: bool,
}

pub fn encode_txn(txn: &SpiTxn) -> Result<Vec<u8>, &'static str> {
    if !txn.cs_asserted {
        return Err("cs-not-asserted");
    }
    if txn.opcode == 0x00 {
        return Err("bad-opcode");
    }
    if txn.payload.len() > 255 {
        return Err("payload-mismatch");
    }
    let mut out = vec![txn.opcode, txn.payload.len() as u8];
    out.extend_from_slice(&txn.payload);
    if txn.with_lrc {
        let lrc = out.iter().fold(0u8, |a, b| a ^ b);
        out.push(lrc);
    }
    Ok(out)
}

pub fn decode_txn(bytes: &[u8], with_lrc: bool, cs_asserted: bool) -> Result<SpiTxn, &'static str> {
    if !cs_asserted {
        return Err("cs-not-asserted");
    }
    if bytes.len() < 2 {
        return Err("truncated");
    }
    let opcode = bytes[0];
    if opcode == 0x00 {
        return Err("bad-opcode");
    }
    let len = bytes[1] as usize;
    let body_end = 2 + len;
    let need = body_end + if with_lrc { 1 } else { 0 };
    if bytes.len() < need {
        return Err("payload-mismatch");
    }
    if bytes.len() > need {
        return Err("trailing-junk");
    }
    if with_lrc {
        let expect = bytes[..body_end].iter().fold(0u8, |a, b| a ^ b);
        if expect != bytes[body_end] {
            return Err("lrc-fail");
        }
    }
    Ok(SpiTxn {
        cs_asserted: true,
        opcode,
        payload: bytes[2..body_end].to_vec(),
        with_lrc,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let t = SpiTxn {
            cs_asserted: true,
            opcode: 0xA5,
            payload: vec![1, 2, 3],
            with_lrc: true,
        };
        let raw = encode_txn(&t).unwrap();
        let d = decode_txn(&raw, true, true).unwrap();
        assert_eq!(d.payload, vec![1, 2, 3]);
    }

    #[test]
    fn cs_and_opcode() {
        let t = SpiTxn {
            cs_asserted: false,
            opcode: 0x01,
            payload: vec![],
            with_lrc: false,
        };
        assert_eq!(encode_txn(&t), Err("cs-not-asserted"));
        assert_eq!(decode_txn(&[0x00, 0x00], false, true), Err("bad-opcode"));
    }
}
