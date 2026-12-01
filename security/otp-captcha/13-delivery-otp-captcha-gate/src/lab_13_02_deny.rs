//! Lab 13-02 — Deny unknown OTP/CAPTCHA policy labels
//! Failure modes: unknown-label · empty · score-cap

pub fn reject_unknown_label(label: &str) -> Result<&'static str, &'static str> {
    match label {
        "hotp" => Ok("hotp"),
        "totp" => Ok("totp"),
        "captcha" => Ok("captcha"),
        "replay" => Ok("replay"),
        "skew" => Ok("skew"),
        "" => Err("empty-label"),
        _ => Err("unknown-label"),
    }
}

pub fn combine_scores(parts: &[u32], cap: u32) -> Result<u32, &'static str> {
    if parts.is_empty() { return Err("empty-parts"); }
    if cap == 0 { return Err("zero-cap"); }
    let mut sum = 0u32;
    for p in parts {
        if *p > cap { return Err("component-over-cap"); }
        sum = sum.saturating_add(*p);
        if sum > cap { return Err("sum-over-cap"); }
    }
    Ok(sum)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn labels_and_scores() {
        assert_eq!(reject_unknown_label("totp").unwrap(), "totp");
        assert_eq!(reject_unknown_label("bypass"), Err("unknown-label"));
        assert_eq!(combine_scores(&[10, 20], 100).unwrap(), 30);
        assert_eq!(combine_scores(&[80, 30], 100), Err("sum-over-cap"));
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

