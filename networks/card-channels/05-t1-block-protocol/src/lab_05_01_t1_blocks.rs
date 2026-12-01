//! Lab 05-01 — T=1 I/R/S-block parse
//! Failure modes: truncated-block · bad-len · unknown-pcb

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockKind {
    IBlock,
    RBlock,
    SBlock,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct T1Block {
    pub nad: u8,
    pub pcb: u8,
    pub len: u8,
    pub inf: Vec<u8>,
    pub lrc: u8,
    pub kind: BlockKind,
}

pub fn pcb_kind(pcb: u8) -> Result<BlockKind, &'static str> {
    // ISO 7816-3: bit7=0 → I; bit7=1 bit6=0 → R; bit7=1 bit6=1 → S
    match (pcb >> 6) & 0b11 {
        0b00 | 0b01 => Ok(BlockKind::IBlock), // 0xxxxxxx
        0b10 => Ok(BlockKind::RBlock),
        0b11 => Ok(BlockKind::SBlock),
        _ => Err("unknown-pcb"),
    }
}

pub fn parse_block(bytes: &[u8]) -> Result<T1Block, &'static str> {
    if bytes.len() < 4 {
        return Err("truncated-block");
    }
    let nad = bytes[0];
    let pcb = bytes[1];
    let len = bytes[2];
    let kind = pcb_kind(pcb)?;
    let need = 3 + len as usize + 1;
    if bytes.len() < need {
        return Err("bad-len");
    }
    if bytes.len() > need {
        return Err("trailing-junk");
    }
    let inf = bytes[3..3 + len as usize].to_vec();
    let lrc = bytes[need - 1];
    Ok(T1Block {
        nad,
        pcb,
        len,
        inf,
        lrc,
        kind,
    })
}

pub fn encode_i_block(nad: u8, pcb: u8, inf: &[u8]) -> Result<Vec<u8>, &'static str> {
    if inf.len() > 254 {
        return Err("bad-len");
    }
    let kind = pcb_kind(pcb)?;
    if kind != BlockKind::IBlock {
        return Err("unknown-pcb");
    }
    let mut out = vec![nad, pcb, inf.len() as u8];
    out.extend_from_slice(inf);
    let lrc = out.iter().fold(0u8, |a, b| a ^ b);
    out.push(lrc);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds() {
        assert_eq!(pcb_kind(0x00).unwrap(), BlockKind::IBlock);
        assert_eq!(pcb_kind(0x40).unwrap(), BlockKind::IBlock);
        assert_eq!(pcb_kind(0x80).unwrap(), BlockKind::RBlock);
        assert_eq!(pcb_kind(0xC0).unwrap(), BlockKind::SBlock);
    }

    #[test]
    fn parse_encoded() {
        let raw = encode_i_block(0x00, 0x00, &[0x01, 0x02]).unwrap();
        let b = parse_block(&raw).unwrap();
        assert_eq!(b.inf, vec![0x01, 0x02]);
        assert_eq!(b.kind, BlockKind::IBlock);
        assert_eq!(parse_block(&[0x00, 0x00]), Err("truncated-block"));
        assert_eq!(parse_block(&[0x00, 0x00, 0x02, 0x01]), Err("bad-len"));
    }
}
