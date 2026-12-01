//! Lab 10-02 — Verify payload against expected CRC

use crate::lab_10_01_crc32_update::crc32;

pub fn verify(data: &[u8], expected: u32) -> bool {
    crc32(data) == expected
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_tamper() {
        let d = b"payload";
        let c = crc32(d);
        assert!(verify(d, c));
        assert!(!verify(b"payloax", c));
    }
}
