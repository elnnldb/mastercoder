//! Lab 01-01 — ATR historical / T0 / TD field parse (data sketch)
//! Failure modes: truncated-atr · bad-ts · missing-t0

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AtrView {
    pub ts: u8,
    pub t0: u8,
    pub y1: u8,
    pub k: u8,
    pub historical: Vec<u8>,
    pub interface_bytes: Vec<u8>,
}

/// Parse a minimal ATR sketch: TS, T0, then optional TA/TB/TC/TD groups, then K historical.
pub fn parse_atr(bytes: &[u8]) -> Result<AtrView, &'static str> {
    if bytes.len() < 2 {
        return Err("truncated-atr");
    }
    let ts = bytes[0];
    if ts != 0x3B && ts != 0x3F {
        return Err("bad-ts");
    }
    let t0 = bytes[1];
    let mut y = (t0 >> 4) & 0x0F;
    let k = t0 & 0x0F;
    let mut i = 2usize;
    let mut interface = Vec::new();
    loop {
        // presence bits are in high nibble of T0/TDi: bit0=TA, bit1=TB, bit2=TC, bit3=TD
        let need = ((y & 0x01) as usize)
            + (((y >> 1) & 0x01) as usize)
            + (((y >> 2) & 0x01) as usize)
            + (((y >> 3) & 0x01) as usize);
        if i + need > bytes.len() {
            return Err("truncated-atr");
        }
        let mut next_y = 0u8;
        for bit in 0..4 {
            if (y >> bit) & 1 == 1 {
                let b = bytes[i];
                interface.push(b);
                i += 1;
                if bit == 3 {
                    next_y = (b >> 4) & 0x0F;
                }
            }
        }
        if (y & 0x08) == 0 {
            break;
        }
        y = next_y;
    }
    if i + k as usize > bytes.len() {
        return Err("truncated-atr");
    }
    let historical = bytes[i..i + k as usize].to_vec();
    Ok(AtrView {
        ts,
        t0,
        y1: (t0 >> 4) & 0x0F,
        k,
        historical,
        interface_bytes: interface,
    })
}

pub fn historical_len(view: &AtrView) -> usize {
    view.historical.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_simple_direct() {
        // TS=3B, T0=00 (Y=0, K=0) — shortest valid sketch
        let atr = [0x3B, 0x00];
        let v = parse_atr(&atr).unwrap();
        assert_eq!(v.ts, 0x3B);
        assert_eq!(v.k, 0);
        assert!(v.historical.is_empty());
        assert!(v.interface_bytes.is_empty());
    }

    #[test]
    fn parse_with_historical() {
        // T0: Y=0, K=3 → three historical bytes
        let atr = [0x3B, 0x03, 0x11, 0x22, 0x33];
        let v = parse_atr(&atr).unwrap();
        assert_eq!(v.historical, vec![0x11, 0x22, 0x33]);
        assert_eq!(historical_len(&v), 3);
    }

    #[test]
    fn parse_with_td_chain() {
        // T0 Y=bit3 (TD1 present) → T0=0x80, TD1=0x00 (no further)
        let atr = [0x3B, 0x80, 0x00];
        let v = parse_atr(&atr).unwrap();
        assert_eq!(v.interface_bytes, vec![0x00]);
        assert_eq!(v.y1, 0x08);
    }
}
