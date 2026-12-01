//! Lab 07-02 — Adler-32 (RFC 1950) for zlib trailer
//! Failure modes: empty · mismatch · trunc-trailer

const MOD: u32 = 65521;

pub fn adler32(data: &[u8]) -> u32 {
    let mut a = 1u32;
    let mut b = 0u32;
    for x in data {
        a = (a + u32::from(*x)) % MOD;
        b = (b + a) % MOD;
    }
    (b << 16) | a
}

pub fn verify_trailer(payload: &[u8], trailer: u32) -> Result<(), &'static str> {
    if payload.is_empty() { return Err("empty"); }
    if adler32(payload) != trailer { return Err("mismatch"); }
    Ok(())
}

pub fn read_trailer(buf: &[u8]) -> Result<(&[u8], u32), &'static str> {
    if buf.len() < 5 { return Err("trunc-trailer"); }
    let (p, t) = buf.split_at(buf.len() - 4);
    let trailer = u32::from_be_bytes([t[0], t[1], t[2], t[3]]);
    verify_trailer(p, trailer)?;
    Ok((p, trailer))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wikipedia_vector() {
        // Adler32("Wikipedia") = 0x11E60398
        assert_eq!(adler32(b"Wikipedia"), 0x11E60398);
        let mut buf = b"Wikipedia".to_vec();
        buf.extend_from_slice(&0x11E60398u32.to_be_bytes());
        assert!(read_trailer(&buf).is_ok());
        assert_eq!(verify_trailer(b"Wikipedia", 1), Err("mismatch"));
    }
}
