//! Lab 02-02 — HOTP verify with exact counter
//! Failure modes: mismatch · bad-digits · empty-code


/// Compact SHA-1 (FIPS 180-1) — teaching implementation for OTP labs.
pub fn sha1(message: &[u8]) -> [u8; 20] {
    fn rotl(x: u32, n: u32) -> u32 { x.rotate_left(n) }
    let bit_len = (message.len() as u64) * 8;
    let mut data = message.to_vec();
    data.push(0x80);
    while (data.len() % 64) != 56 { data.push(0); }
    data.extend_from_slice(&bit_len.to_be_bytes());
    let mut h: [u32; 5] = [0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0];
    for chunk in data.chunks_exact(64) {
        let mut w = [0u32; 80];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[i*4], chunk[i*4+1], chunk[i*4+2], chunk[i*4+3]]);
        }
        for i in 16..80 {
            w[i] = rotl(w[i-3] ^ w[i-8] ^ w[i-14] ^ w[i-16], 1);
        }
        let (mut a, mut b, mut c, mut d, mut e) = (h[0], h[1], h[2], h[3], h[4]);
        for i in 0..80 {
            let (f, k) = match i {
                0..=19 => ((b & c) | ((!b) & d), 0x5A827999),
                20..=39 => (b ^ c ^ d, 0x6ED9EBA1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1BBCDC),
                _ => (b ^ c ^ d, 0xCA62C1D6),
            };
            let temp = rotl(a, 5).wrapping_add(f).wrapping_add(e).wrapping_add(k).wrapping_add(w[i]);
            e = d; d = c; c = rotl(b, 30); b = a; a = temp;
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
    }
    let mut out = [0u8; 20];
    for (i, v) in h.iter().enumerate() {
        out[i*4..i*4+4].copy_from_slice(&v.to_be_bytes());
    }
    out
}

pub fn hmac_sha1(key: &[u8], msg: &[u8]) -> [u8; 20] {
    let mut key = key.to_vec();
    if key.len() > 64 {
        key = sha1(&key).to_vec();
    }
    key.resize(64, 0);
    let mut ipad = [0u8; 64];
    let mut opad = [0u8; 64];
    for i in 0..64 {
        ipad[i] = key[i] ^ 0x36;
        opad[i] = key[i] ^ 0x5c;
    }
    let mut inner = ipad.to_vec();
    inner.extend_from_slice(msg);
    let ih = sha1(&inner);
    let mut outer = opad.to_vec();
    outer.extend_from_slice(&ih);
    sha1(&outer)
}

pub fn dynamic_truncate(hs: &[u8; 20]) -> u32 {
    let offset = (hs[19] & 0x0f) as usize;
    let bin = ((hs[offset] as u32 & 0x7f) << 24)
        | ((hs[offset + 1] as u32) << 16)
        | ((hs[offset + 2] as u32) << 8)
        | (hs[offset + 3] as u32);
    bin
}

pub fn hotp(key: &[u8], counter: u64, digits: u32) -> Result<u32, &'static str> {
    if !(6..=8).contains(&digits) { return Err("bad-digits"); }
    let msg = counter.to_be_bytes();
    let hs = hmac_sha1(key, &msg);
    let bin = dynamic_truncate(&hs);
    let modulo = 10u32.pow(digits);
    Ok(bin % modulo)
}


pub fn verify_hotp(key: &[u8], counter: u64, digits: u32, code: &str) -> Result<(), &'static str> {
    if code.is_empty() { return Err("empty-code"); }
    if code.len() != digits as usize { return Err("bad-digits"); }
    if !code.chars().all(|c| c.is_ascii_digit()) { return Err("non-digit"); }
    let expect = hotp(key, counter, digits)?;
    let got: u32 = code.parse().map_err(|_| "parse")?;
    if got != expect { return Err("mismatch"); }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    const KEY: &[u8] = b"12345678901234567890";
    #[test]
    fn accepts_rfc0() {
        assert!(verify_hotp(KEY, 0, 6, "755224").is_ok());
    }
    #[test]
    fn rejects_bad() {
        assert_eq!(verify_hotp(KEY, 0, 6, "000000"), Err("mismatch"));
        assert_eq!(verify_hotp(KEY, 0, 6, ""), Err("empty-code"));
        assert_eq!(verify_hotp(KEY, 0, 6, "75522a"), Err("non-digit"));
    }
}
