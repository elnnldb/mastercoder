//! Lab 02-01 — Ethernet II header span
//!
//! **WHY:** DPI needs exact byte spans, not “best effort” parses.
//! **WORKED EXAMPLE:** dst/src/type spans; reject if < 14 bytes.
//! **HARD MODE:** Wipe; rebuild `parse_ethernet`.
//! AUTHORIZED LAB ONLY — synthetic frames.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EthSpans {
    pub dst: (usize, usize),
    pub src: (usize, usize),
    pub ethertype: (usize, usize),
    pub payload_start: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    Truncated,
}

pub fn parse_ethernet(frame: &[u8]) -> Result<(EthSpans, u16), ParseError> {
    if frame.len() < 14 {
        return Err(ParseError::Truncated);
    }
    let ethertype = u16::from_be_bytes([frame[12], frame[13]]);
    Ok((
        EthSpans {
            dst: (0, 6),
            src: (6, 12),
            ethertype: (12, 14),
            payload_start: 14,
        },
        ethertype,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spans_and_type() {
        let mut f = vec![0u8; 14];
        f[12] = 0x08;
        f[13] = 0x00;
        let (sp, t) = parse_ethernet(&f).unwrap();
        assert_eq!(t, 0x0800);
        assert_eq!(sp.dst, (0, 6));
        assert_eq!(sp.payload_start, 14);
    }

    #[test]
    fn rejects_short() {
        assert_eq!(parse_ethernet(&[0u8; 13]), Err(ParseError::Truncated));
    }
}
