//! Lab 10-02 — CRC32 verify (IEEE) fail-closed
//! Failure modes: trunc · mismatch · empty

pub fn crc32_ieee(data: &[u8]) -> u32 {
    let mut crc = 0xFFFFFFFFu32;
    for b in data {
        crc ^= u32::from(*b);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB88320 & mask);
        }
    }
    !crc
}

pub fn verify(data: &[u8], expect: u32) -> Result<(), &'static str> {
    if data.is_empty() { return Err("empty"); }
    if crc32_ieee(data) != expect { return Err("mismatch"); }
    Ok(())
}

pub fn append_frame(payload: &[u8]) -> Result<Vec<u8>, &'static str> {
    if payload.is_empty() { return Err("empty"); }
    let mut out = payload.to_vec();
    out.extend_from_slice(&crc32_ieee(payload).to_be_bytes());
    Ok(out)
}

pub fn split_frame(frame: &[u8]) -> Result<(&[u8], u32), &'static str> {
    if frame.len() < 5 { return Err("trunc"); }
    let (payload, crc_bytes) = frame.split_at(frame.len() - 4);
    let crc = u32::from_be_bytes([crc_bytes[0], crc_bytes[1], crc_bytes[2], crc_bytes[3]]);
    verify(payload, crc)?;
    Ok((payload, crc))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn known_and_frame() {
        // CRC32("123456789") = 0xCBF43926
        assert_eq!(crc32_ieee(b"123456789"), 0xCBF43926);
        let f = append_frame(b"hi").unwrap();
        assert_eq!(split_frame(&f).unwrap().0, b"hi");
        assert_eq!(split_frame(&f[..3]), Err("trunc"));
        assert_eq!(split_frame(&f[..f.len()-1]), Err("mismatch"));
    }
}
