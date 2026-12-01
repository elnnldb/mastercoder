//! AEAD egress lab — AUTHORIZED LAB ONLY; teaching XOR+tag sketch.

#[derive(Debug, Clone)]
pub struct Sealed { pub key_id: String, pub ct: Vec<u8>, pub tag: [u8; 4] }

fn tag4(key: &[u8], aad: &[u8], ct: &[u8]) -> [u8; 4] {
    let mut t = [0u8; 4];
    for (i, b) in aad.iter().chain(ct.iter()).enumerate() {
        t[i % 4] ^= b.wrapping_add(key[i % key.len()]);
    }
    t
}

pub fn seal(kid: &str, key: &[u8], aad: &[u8], pt: &[u8]) -> Sealed {
    let ct: Vec<u8> = pt.iter().enumerate().map(|(i,b)| b ^ key[i % key.len()]).collect();
    let tag = tag4(key, aad, &ct);
    Sealed { key_id: kid.into(), ct, tag }
}

pub fn open(kid: &str, key: &[u8], aad: &[u8], s: &Sealed) -> Option<Vec<u8>> {
    if s.key_id != kid { return None; }
    if tag4(key, aad, &s.ct) != s.tag { return None; }
    Some(s.ct.iter().enumerate().map(|(i,b)| b ^ key[i % key.len()]).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn seal_open() {
        let s = seal("k1", b"keykeykeykeykeyk", b"aad", b"msg");
        assert_eq!(open("k1", b"keykeykeykeykeyk", b"aad", &s).unwrap(), b"msg");
        let mut bad = s.clone(); bad.tag[0] ^= 1;
        assert!(open("k1", b"keykeykeykeykeyk", b"aad", &bad).is_none());
    }
}
