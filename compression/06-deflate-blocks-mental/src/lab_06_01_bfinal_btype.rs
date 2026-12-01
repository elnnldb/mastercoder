//! Lab 06-01 — RFC 1951 block header bits: BFINAL (1) + BTYPE (2)

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BType {
    Stored = 0,
    Fixed = 1,
    Dynamic = 2,
    Reserved = 3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlockHdr {
    pub bfinal: bool,
    pub btype: BType,
}

pub fn parse_block_hdr(first_bits: u8) -> BlockHdr {
    // low 3 bits: bit0=BFINAL, bit1-2=BTYPE (LSB-first as DEFLATE)
    let bfinal = (first_bits & 1) != 0;
    let btype = match (first_bits >> 1) & 3 {
        0 => BType::Stored,
        1 => BType::Fixed,
        2 => BType::Dynamic,
        _ => BType::Reserved,
    };
    BlockHdr { bfinal, btype }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses() {
        // BFINAL=1, BTYPE=00 → 0b001
        let h = parse_block_hdr(0b001);
        assert!(h.bfinal);
        assert_eq!(h.btype, BType::Stored);
        // BFINAL=0, BTYPE=10 dynamic → 0b100
        let h2 = parse_block_hdr(0b100);
        assert!(!h2.bfinal);
        assert_eq!(h2.btype, BType::Dynamic);
    }
}
