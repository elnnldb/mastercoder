//! Lab 13-02 — Deny unknown runtime-debug labels
//! Failure modes: unknown · empty · score-cap

pub fn reject_unknown(label: &str) -> Result<&'static str, &'static str> {
    match label {
        "attach" => Ok("attach"),
        "valgrind" => Ok("valgrind"),
        "asan" => Ok("asan"),
        "core" => Ok("core"),
        "redact" => Ok("redact"),
        "" => Err("empty"),
        _ => Err("unknown"),
    }
}

pub fn combine(parts: &[u32], cap: u32) -> Result<u32, &'static str> {
    if parts.is_empty() { return Err("empty"); }
    if cap == 0 { return Err("zero-cap"); }
    let mut s = 0u32;
    for p in parts {
        if *p > cap { return Err("component-over-cap"); }
        s = s.saturating_add(*p);
        if s > cap { return Err("sum-over-cap"); }
    }
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn labels() {
        assert_eq!(reject_unknown("valgrind").unwrap(), "valgrind");
        assert_eq!(reject_unknown("frida-stealth"), Err("unknown"));
        assert_eq!(combine(&[10, 20], 100).unwrap(), 30);
    }
}


pub fn reject_empty(s: &str) -> Result<&str, &'static str> {
    if s.trim().is_empty() { Err("empty") } else { Ok(s) }
}

pub fn clamp_u64(v: u64, max: u64) -> Result<u64, &'static str> {
    if max == 0 { return Err("zero-max"); }
    if v > max { Err("over-max") } else { Ok(v) }
}

#[cfg(test)]
mod hardened_extra {
    use super::*;
    #[test]
    fn empty_and_clamp() {
        assert_eq!(reject_empty(" "), Err("empty"));
        assert_eq!(clamp_u64(9, 5), Err("over-max"));
        assert_eq!(clamp_u64(3, 5).unwrap(), 3);
    }
}

