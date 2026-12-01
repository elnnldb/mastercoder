//! Lab 02-01 — CAPDU encode (cases 1–4)
//! Failure modes: bad-lc · data-mismatch · le-overflow

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Capdu {
    pub cla: u8,
    pub ins: u8,
    pub p1: u8,
    pub p2: u8,
    pub data: Vec<u8>,
    pub le: Option<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Case {
    Case1,
    Case2,
    Case3,
    Case4,
}

pub fn classify(cmd: &Capdu) -> Case {
    match (cmd.data.is_empty(), cmd.le) {
        (true, None) => Case::Case1,
        (true, Some(_)) => Case::Case2,
        (false, None) => Case::Case3,
        (false, Some(_)) => Case::Case4,
    }
}

pub fn encode(cmd: &Capdu) -> Result<Vec<u8>, &'static str> {
    if cmd.data.len() > 255 {
        return Err("bad-lc");
    }
    let mut out = vec![cmd.cla, cmd.ins, cmd.p1, cmd.p2];
    match classify(cmd) {
        Case::Case1 => {}
        Case::Case2 => {
            let le = cmd.le.ok_or("missing-le")?;
            out.push(le);
        }
        Case::Case3 => {
            let lc = cmd.data.len() as u8;
            if lc == 0 {
                return Err("bad-lc");
            }
            out.push(lc);
            out.extend_from_slice(&cmd.data);
        }
        Case::Case4 => {
            let lc = cmd.data.len() as u8;
            if lc == 0 {
                return Err("bad-lc");
            }
            let le = cmd.le.ok_or("missing-le")?;
            out.push(lc);
            out.extend_from_slice(&cmd.data);
            out.push(le);
        }
    }
    Ok(out)
}

pub fn select_aid(aid: &[u8]) -> Result<Vec<u8>, &'static str> {
    if aid.is_empty() {
        return Err("empty-aid");
    }
    if aid.len() > 16 {
        return Err("aid-too-long");
    }
    encode(&Capdu {
        cla: 0x00,
        ins: 0xA4,
        p1: 0x04,
        p2: 0x00,
        data: aid.to_vec(),
        le: Some(0x00),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case1() {
        let c = Capdu { cla: 0x00, ins: 0xB0, p1: 0, p2: 0, data: vec![], le: None };
        assert_eq!(classify(&c), Case::Case1);
        assert_eq!(encode(&c).unwrap(), vec![0x00, 0xB0, 0, 0]);
    }

    #[test]
    fn case2_and_4() {
        let c2 = Capdu { cla: 0x00, ins: 0xB0, p1: 0, p2: 0, data: vec![], le: Some(0x10) };
        assert_eq!(encode(&c2).unwrap(), vec![0x00, 0xB0, 0, 0, 0x10]);
        let c4 = Capdu {
            cla: 0x00, ins: 0xA4, p1: 0x04, p2: 0x00,
            data: vec![0xA0, 0x00], le: Some(0x00),
        };
        assert_eq!(classify(&c4), Case::Case4);
        assert_eq!(encode(&c4).unwrap(), vec![0x00, 0xA4, 0x04, 0x00, 0x02, 0xA0, 0x00, 0x00]);
    }

    #[test]
    fn select_aid_golden() {
        let bytes = select_aid(&[0xA0, 0x00, 0x00, 0x00, 0x03]).unwrap();
        assert_eq!(&bytes[..4], &[0x00, 0xA4, 0x04, 0x00]);
        assert_eq!(bytes[4], 5);
        assert_eq!(select_aid(&[]), Err("empty-aid"));
    }
}
