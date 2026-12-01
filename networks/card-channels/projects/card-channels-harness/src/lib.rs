//! Capstone adversarial gates for card-channels track.
//! DEFENSIVE: parse/validate only — no clone/relay/key extract.

/// Golden SELECT-by-name CAPDU (case 4).
pub fn golden_select_apdu() -> Vec<u8> {
    vec![0x00, 0xA4, 0x04, 0x00, 0x05, 0xA0, 0x00, 0x00, 0x00, 0x03, 0x00]
}

pub fn validate_golden_apdu(bytes: &[u8]) -> Result<(), &'static str> {
    if bytes.len() < 4 {
        return Err("invalid-apdu");
    }
    if bytes[0] != 0x00 || bytes[1] != 0xA4 || bytes[2] != 0x04 {
        return Err("vector-mismatch");
    }
    if bytes.len() < 5 {
        return Err("bad-lc");
    }
    let lc = bytes[4] as usize;
    if lc == 0 {
        return Err("bad-lc");
    }
    if bytes.len() < 5 + lc {
        return Err("bad-lc");
    }
    Ok(())
}

pub fn t1_lrc(bytes_without_lrc: &[u8]) -> u8 {
    bytes_without_lrc.iter().fold(0u8, |a, b| a ^ b)
}

pub fn verify_t1_block(block: &[u8]) -> Result<(), &'static str> {
    if block.len() < 4 {
        return Err("truncated-block");
    }
    let body = &block[..block.len() - 1];
    let lrc = block[block.len() - 1];
    if t1_lrc(body) != lrc {
        return Err("lrc-fail");
    }
    Ok(())
}

pub fn encode_t1_i(nad: u8, pcb: u8, inf: &[u8]) -> Vec<u8> {
    let mut out = vec![nad, pcb, inf.len() as u8];
    out.extend_from_slice(inf);
    let lrc = t1_lrc(&out);
    out.push(lrc);
    out
}

pub fn gate_swp_length(header_and_payload: &[u8]) -> Result<(), &'static str> {
    if header_and_payload.len() < 4 {
        return Err("truncated-header");
    }
    let claimed = u16::from_be_bytes([header_and_payload[2], header_and_payload[3]]) as usize;
    if claimed > header_and_payload.len() - 4 {
        return Err("bad-length");
    }
    Ok(())
}

pub fn gate_spi_overrun(claimed_payload: usize, rx_cap: usize) -> Result<(), &'static str> {
    if claimed_payload > rx_cap {
        Err("spi-overrun")
    } else {
        Ok(())
    }
}

pub fn gate_gp_select_aid(aid: &[u8]) -> Result<(), &'static str> {
    if aid.is_empty() {
        Err("empty-aid")
    } else if aid.len() > 16 {
        Err("aid-too-long")
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn golden_apdu_vector() {
        let g = golden_select_apdu();
        assert!(validate_golden_apdu(&g).is_ok());
        assert_eq!(validate_golden_apdu(&g[..4]), Err("bad-lc"));
        let mut bad = g.clone();
        bad[1] = 0xB0;
        assert_eq!(validate_golden_apdu(&bad), Err("vector-mismatch"));
    }

    #[test]
    fn t1_lrc_fail() {
        let mut block = encode_t1_i(0x00, 0x00, &[0x01, 0x02, 0x03]);
        assert!(verify_t1_block(&block).is_ok());
        let last = block.len() - 1;
        block[last] ^= 0xFF;
        assert_eq!(verify_t1_block(&block), Err("lrc-fail"));
    }

    #[test]
    fn swp_bad_len() {
        // type=CLT flags=0 len=8 but only 2 bytes follow
        let frame = [0x02u8, 0x00, 0x00, 0x08, 0xAA, 0xBB];
        assert_eq!(gate_swp_length(&frame), Err("bad-length"));
        let ok = [0x01u8, 0x00, 0x00, 0x02, 0x10, 0x20];
        assert!(gate_swp_length(&ok).is_ok());
    }

    #[test]
    fn spi_overrun() {
        assert_eq!(gate_spi_overrun(64, 32), Err("spi-overrun"));
        assert!(gate_spi_overrun(16, 32).is_ok());
    }

    #[test]
    fn gp_empty_aid() {
        assert_eq!(gate_gp_select_aid(&[]), Err("empty-aid"));
        assert!(gate_gp_select_aid(&[0xA0, 0x00, 0x00, 0x00, 0x03]).is_ok());
    }
}
