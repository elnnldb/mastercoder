//! Lab 16-01 — Golden frame lossless accept
//!
//! **WHY:** Delivery needs goldens that prove accept path fidelity.
//! **WORKED EXAMPLE:** Golden Ethernet+IPv4 minimal frame parses cleanly.
//! **HARD MODE:** Wipe; rebuild golden accept check.
//! AUTHORIZED LAB ONLY.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GoldenError {
    Truncated,
    BadEthertype,
    BadIpv4,
}

pub fn accept_golden_frame(frame: &[u8]) -> Result<(), GoldenError> {
    if frame.len() < 34 {
        return Err(GoldenError::Truncated);
    }
    let et = u16::from_be_bytes([frame[12], frame[13]]);
    if et != 0x0800 {
        return Err(GoldenError::BadEthertype);
    }
    if frame[14] != 0x45 {
        return Err(GoldenError::BadIpv4);
    }
    Ok(())
}

pub fn golden_minimal_ipv4_tcp() -> Vec<u8> {
    let mut f = vec![0u8; 54]; // 14 eth + 20 ip + 20 tcp
    f[12] = 0x08;
    f[13] = 0x00;
    f[14] = 0x45;
    f[16] = 0x00;
    f[17] = 40; // totlen 40
    f[23] = 6; // TCP
    f
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn golden_accepts() {
        let g = golden_minimal_ipv4_tcp();
        assert_eq!(accept_golden_frame(&g), Ok(()));
        assert!(accept_golden_frame(&g[..20]).is_err());
    }
}
