//! Lab 04-01 — RRSIG field layout (data only)
//!
//! **WHY:** RRSIG RDATA starts with fixed fields before signature octets.
//! **WORKED EXAMPLE:** Parse type_covered..key_tag from a synthetic buffer.
//! **HARD MODE:** Wipe; rebuild field offsets.
//! DEFENSIVE — **no** signature forge / crypto verify in this track.

/// Fixed portion before signer name + signature (RFC 4034 §3.1), excluding
/// signer name and signature: 18 bytes.
pub const RRSIG_FIXED_LEN: usize = 18;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RrsigFixed {
    pub type_covered: u16,
    pub algorithm: u8,
    pub labels: u8,
    pub original_ttl: u32,
    pub signature_expiration: u32,
    pub signature_inception: u32,
    pub key_tag: u16,
}

pub fn parse_rrsig_fixed(buf: &[u8]) -> Option<RrsigFixed> {
    if buf.len() < RRSIG_FIXED_LEN {
        return None;
    }
    Some(RrsigFixed {
        type_covered: u16::from_be_bytes([buf[0], buf[1]]),
        algorithm: buf[2],
        labels: buf[3],
        original_ttl: u32::from_be_bytes([buf[4], buf[5], buf[6], buf[7]]),
        signature_expiration: u32::from_be_bytes([buf[8], buf[9], buf[10], buf[11]]),
        signature_inception: u32::from_be_bytes([buf[12], buf[13], buf[14], buf[15]]),
        key_tag: u16::from_be_bytes([buf[16], buf[17]]),
    })
}

pub fn encode_rrsig_fixed(f: &RrsigFixed) -> [u8; RRSIG_FIXED_LEN] {
    let mut o = [0u8; RRSIG_FIXED_LEN];
    o[0..2].copy_from_slice(&f.type_covered.to_be_bytes());
    o[2] = f.algorithm;
    o[3] = f.labels;
    o[4..8].copy_from_slice(&f.original_ttl.to_be_bytes());
    o[8..12].copy_from_slice(&f.signature_expiration.to_be_bytes());
    o[12..16].copy_from_slice(&f.signature_inception.to_be_bytes());
    o[16..18].copy_from_slice(&f.key_tag.to_be_bytes());
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_fixed_golden() {
        let f = RrsigFixed {
            type_covered: 1, // A
            algorithm: 8,    // RSASHA256 (field value only)
            labels: 2,
            original_ttl: 3600,
            signature_expiration: 1_700_000_000,
            signature_inception: 1_699_000_000,
            key_tag: 12345,
        };
        let b = encode_rrsig_fixed(&f);
        assert_eq!(parse_rrsig_fixed(&b).unwrap(), f);
    }

    #[test]
    fn short_fails() {
        assert!(parse_rrsig_fixed(&[0u8; 17]).is_none());
    }
}
