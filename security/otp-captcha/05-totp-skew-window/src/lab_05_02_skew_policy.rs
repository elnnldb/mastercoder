//! Lab 05-02 — Skew policy caps
//! Failure modes: skew-too-wide · negative-skew · step-zero

pub fn clamp_skew(requested: i64, max_abs: i64) -> Result<i64, &'static str> {
    if max_abs < 0 { return Err("negative-max"); }
    if requested < 0 { return Err("negative-skew"); }
    if requested > max_abs { return Err("skew-too-wide"); }
    Ok(requested)
}

pub fn production_defaults(step: u64) -> Result<(u64, i64), &'static str> {
    if step == 0 { return Err("step-zero"); }
    // common: 30s step, ±1 window
    Ok((step, 1))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clamps() {
        assert_eq!(clamp_skew(1, 2).unwrap(), 1);
        assert_eq!(clamp_skew(5, 2), Err("skew-too-wide"));
        assert_eq!(production_defaults(30).unwrap(), (30, 1));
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

