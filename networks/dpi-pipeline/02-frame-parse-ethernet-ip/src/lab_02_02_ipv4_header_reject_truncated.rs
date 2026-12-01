//! Lab 02-02 — IPv4 header; reject truncated
//!
//! **WHY:** Truncated IPv4 must fail closed — never silently continue.
//! **WORKED EXAMPLE:** Require ihl*4 bytes and totlen consistency.
//! **HARD MODE:** Wipe; rebuild `parse_ipv4`.
//! AUTHORIZED LAB ONLY — RFC 791 sketch.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ipv4Info {
    pub ihl: u8,
    pub total_length: u16,
    pub protocol: u8,
    pub header_end: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ipv4Error {
    Truncated,
    BadIhl,
    LengthMismatch,
}

pub fn parse_ipv4(buf: &[u8]) -> Result<Ipv4Info, Ipv4Error> {
    if buf.len() < 20 {
        return Err(Ipv4Error::Truncated);
    }
    let ver_ihl = buf[0];
    let version = ver_ihl >> 4;
    let ihl = ver_ihl & 0x0f;
    if version != 4 || ihl < 5 {
        return Err(Ipv4Error::BadIhl);
    }
    let header_len = (ihl as usize) * 4;
    if buf.len() < header_len {
        return Err(Ipv4Error::Truncated);
    }
    let total_length = u16::from_be_bytes([buf[2], buf[3]]);
    if (total_length as usize) < header_len || (total_length as usize) > buf.len() {
        return Err(Ipv4Error::LengthMismatch);
    }
    Ok(Ipv4Info {
        ihl,
        total_length,
        protocol: buf[9],
        header_end: header_len,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn minimal_ipv4(total: u16, proto: u8) -> Vec<u8> {
        let mut b = vec![0u8; total as usize];
        b[0] = 0x45;
        b[2] = (total >> 8) as u8;
        b[3] = (total & 0xff) as u8;
        b[9] = proto;
        b
    }

    #[test]
    fn parses_minimal() {
        let b = minimal_ipv4(20, 6);
        let info = parse_ipv4(&b).unwrap();
        assert_eq!(info.ihl, 5);
        assert_eq!(info.protocol, 6);
        assert_eq!(info.header_end, 20);
    }

    #[test]
    fn rejects_truncated() {
        assert_eq!(parse_ipv4(&[0x45, 0, 0, 20]), Err(Ipv4Error::Truncated));
        let mut b = minimal_ipv4(20, 6);
        b.truncate(19);
        // totlen says 20 but buf is 19 → Truncated at header check OR LengthMismatch
        // header_len=20 > buf.len=19 → Truncated
        assert_eq!(parse_ipv4(&b), Err(Ipv4Error::Truncated));
    }
}
