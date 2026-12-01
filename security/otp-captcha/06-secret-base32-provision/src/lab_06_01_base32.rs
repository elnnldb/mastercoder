//! Lab 06-01 — Base32 decode for otpauth secrets (RFC 4648)
//! Failure modes: bad-alphabet · pad-error · empty

const ALPH: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

pub fn base32_decode(input: &str) -> Result<Vec<u8>, &'static str> {
    let s: String = input.chars().filter(|c| *c != '=' && !c.is_whitespace()).map(|c| c.to_ascii_uppercase()).collect();
    if s.is_empty() { return Err("empty"); }
    let mut bits: u32 = 0;
    let mut nbits: u32 = 0;
    let mut out = Vec::new();
    for ch in s.bytes() {
        let val = ALPH.iter().position(|a| *a == ch).ok_or("bad-alphabet")? as u32;
        bits = (bits << 5) | val;
        nbits += 5;
        if nbits >= 8 {
            nbits -= 8;
            out.push((bits >> nbits) as u8);
            bits &= (1 << nbits) - 1;
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn decodes_known() {
        // "MY======" -> "f" in RFC 4648
        assert_eq!(base32_decode("MY======").unwrap(), b"f");
        assert_eq!(base32_decode(""), Err("empty"));
        assert_eq!(base32_decode("M1"), Err("bad-alphabet"));
    }
}


pub fn reject_empty(s: &str) -> Result<&str, &'static str> {
    if s.trim().is_empty() { Err("empty") } else { Ok(s) }
}

pub fn clamp_u32(v: u32, max: u32) -> Result<u32, &'static str> {
    if max == 0 { return Err("zero-max"); }
    if v > max { Err("over-max") } else { Ok(v) }
}

#[cfg(test)]
mod hardened_extra {
    use super::*;
    #[test]
    fn empty_and_clamp() {
        assert_eq!(reject_empty("  "), Err("empty"));
        assert_eq!(clamp_u32(3, 2), Err("over-max"));
        assert_eq!(clamp_u32(1, 2).unwrap(), 1);
    }
}

