//! Lab 13-02 — Mutating a golden input must change digest of encoded form

pub fn xor_checksum(data: &[u8]) -> u8 {
    data.iter().fold(0u8, |a, b| a ^ b)
}

pub fn encode_identity_framed(data: &[u8]) -> Vec<u8> {
    let mut v = Vec::with_capacity(2 + data.len());
    v.push((data.len() >> 8) as u8);
    v.push((data.len() & 0xff) as u8);
    v.extend_from_slice(data);
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mutate_changes() {
        let a = encode_identity_framed(b"golden");
        let mut b_src = b"golden".to_vec();
        b_src[0] ^= 1;
        let b = encode_identity_framed(&b_src);
        assert_ne!(xor_checksum(&a), xor_checksum(&b));
    }
}
