//! Lab 10-01 — GlobalPlatform SELECT AID
//! Failure modes: empty-aid · wrong-cla · aid-too-long · bad-ins

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectAid {
    pub cla: u8,
    pub aid: Vec<u8>,
    pub le: u8,
}

pub fn validate_select(cmd: &SelectAid) -> Result<(), &'static str> {
    // base channel CLA for SELECT by name is typically 0x00 (channel 0)
    if cmd.cla != 0x00 && (cmd.cla & 0xFC) != 0x00 {
        // allow only logical-channel low bits later; here require classic 0x00..0x03
        if cmd.cla > 0x03 {
            return Err("wrong-cla");
        }
    }
    if cmd.cla > 0x03 {
        return Err("wrong-cla");
    }
    if cmd.aid.is_empty() {
        return Err("empty-aid");
    }
    if cmd.aid.len() > 16 {
        return Err("aid-too-long");
    }
    Ok(())
}

pub fn encode_select(cmd: &SelectAid) -> Result<Vec<u8>, &'static str> {
    validate_select(cmd)?;
    let mut out = vec![cmd.cla, 0xA4, 0x04, 0x00, cmd.aid.len() as u8];
    out.extend_from_slice(&cmd.aid);
    out.push(cmd.le);
    Ok(out)
}

pub fn decode_select_header(bytes: &[u8]) -> Result<SelectAid, &'static str> {
    if bytes.len() < 5 {
        return Err("truncated");
    }
    if bytes[1] != 0xA4 {
        return Err("bad-ins");
    }
    if bytes[2] != 0x04 {
        return Err("wrong-p1");
    }
    let lc = bytes[4] as usize;
    if lc == 0 {
        return Err("empty-aid");
    }
    if bytes.len() < 5 + lc + 1 {
        return Err("truncated");
    }
    let aid = bytes[5..5 + lc].to_vec();
    let le = bytes[5 + lc];
    let cmd = SelectAid {
        cla: bytes[0],
        aid,
        le,
    };
    validate_select(&cmd)?;
    Ok(cmd)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_ok() {
        let cmd = SelectAid {
            cla: 0x00,
            aid: vec![0xA0, 0x00, 0x00, 0x01, 0x51],
            le: 0x00,
        };
        let raw = encode_select(&cmd).unwrap();
        assert_eq!(&raw[..4], &[0x00, 0xA4, 0x04, 0x00]);
        assert_eq!(decode_select_header(&raw).unwrap().aid, cmd.aid);
    }

    #[test]
    fn rejects() {
        assert_eq!(
            validate_select(&SelectAid {
                cla: 0x00,
                aid: vec![],
                le: 0
            }),
            Err("empty-aid")
        );
        assert_eq!(
            validate_select(&SelectAid {
                cla: 0x80,
                aid: vec![1],
                le: 0
            }),
            Err("wrong-cla")
        );
        assert_eq!(decode_select_header(&[0x00, 0xB0, 0x04, 0x00, 0x01, 0xAA, 0x00]), Err("bad-ins"));
    }
}
