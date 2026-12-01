//! Lab 04-02 — URL-safe secret
//!
//! **WHY:** Tokens often appear in URLs/headers; use URL-safe base64 without padding.
//!
//! **WORKED EXAMPLE:** generate and validate charset/length.
//!
//! **HARD MODE:** blank and rebuild in 48h.

use ring::rand::{SecureRandom, SystemRandom};

const TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// Encode raw bytes as URL-safe base64 without `=` padding.
pub fn encode_urlsafe(raw: &[u8]) -> String {
    let mut out = String::new();
    let mut i = 0;
    while i < raw.len() {
        let b0 = raw[i] as u32;
        let b1 = if i + 1 < raw.len() { raw[i + 1] as u32 } else { 0 };
        let b2 = if i + 2 < raw.len() { raw[i + 2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        if i + 1 < raw.len() {
            out.push(TABLE[((n >> 6) & 63) as usize] as char);
        }
        if i + 2 < raw.len() {
            out.push(TABLE[(n & 63) as usize] as char);
        }
        i += 3;
    }
    out
}

pub fn urlsafe_secret(nbytes: usize) -> Result<String, &'static str> {
    if nbytes < 16 {
        return Err("refusing short secrets");
    }
    let rng = SystemRandom::new();
    let mut raw = vec![0u8; nbytes];
    rng.fill(&mut raw).map_err(|_| "CSPRNG failure")?;
    Ok(encode_urlsafe(&raw))
}

pub fn looks_urlsafe(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn charset_and_refuse() {
        assert!(urlsafe_secret(8).is_err());
        let s = urlsafe_secret(32).unwrap();
        assert!(looks_urlsafe(&s));
        assert!(s.len() >= 40); // 32 bytes → ~43 chars without padding
    }
}
