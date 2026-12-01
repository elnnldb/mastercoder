//! Lab 04-02 — Time-step counter math
//! Failure modes: step-zero · time-before-epoch-doc

pub fn time_counter(unix_time: u64, t0: u64, step: u64) -> Result<u64, &'static str> {
    if step == 0 { return Err("step-zero"); }
    if unix_time < t0 { return Err("before-t0"); }
    Ok((unix_time - t0) / step)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn steps() {
        assert_eq!(time_counter(59, 0, 30).unwrap(), 1);
        assert_eq!(time_counter(30, 0, 30).unwrap(), 1);
        assert_eq!(time_counter(29, 0, 30).unwrap(), 0);
    }
    #[test]
    fn closed() {
        assert_eq!(time_counter(10, 0, 0), Err("step-zero"));
        assert_eq!(time_counter(5, 10, 30), Err("before-t0"));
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

