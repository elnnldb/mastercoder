//! Lab 08-02 — CAPTCHA difficulty ladder
//! Failure modes: unknown-tier · empty

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tier { Low, Medium, High }

pub fn parse_tier(s: &str) -> Result<Tier, &'static str> {
    match s {
        "low" => Ok(Tier::Low),
        "medium" => Ok(Tier::Medium),
        "high" => Ok(Tier::High),
        "" => Err("empty"),
        _ => Err("unknown-tier"),
    }
}

pub fn min_answer_len(t: Tier) -> usize {
    match t { Tier::Low => 4, Tier::Medium => 5, Tier::High => 6 }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ladder() {
        assert_eq!(min_answer_len(parse_tier("high").unwrap()), 6);
        assert_eq!(parse_tier("nope"), Err("unknown-tier"));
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

