//! Percent canary split with deterministic roll.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lane { Stable, Canary }

pub fn validate_percent(p: u8) -> Result<u8, &'static str> {
    if p > 100 { Err("percent-over-100") } else { Ok(p) }
}

/// roll in 0..100 from key hash
pub fn roll(key: &str) -> u8 {
    let mut h: u32 = 2166136261;
    for b in key.as_bytes() {
        h ^= *b as u32;
        h = h.wrapping_mul(16777619);
    }
    (h % 100) as u8
}

pub fn pick_lane(key: &str, canary_percent: u8) -> Result<Lane, &'static str> {
    let p = validate_percent(canary_percent)?;
    if key.is_empty() { return Err("empty-key"); }
    Ok(if roll(key) < p { Lane::Canary } else { Lane::Stable })
}

pub fn cluster(lane: Lane) -> &'static str {
    match lane { Lane::Stable => "stable-v1", Lane::Canary => "canary-v2" }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounds_and_map() {
        assert_eq!(validate_percent(101), Err("percent-over-100"));
        assert_eq!(pick_lane("user-1", 0).unwrap(), Lane::Stable);
        assert_eq!(pick_lane("user-1", 100).unwrap(), Lane::Canary);
        assert_eq!(cluster(Lane::Canary), "canary-v2");
    }

    #[test]
    fn deterministic() {
        let a = pick_lane("abc", 50).unwrap();
        let b = pick_lane("abc", 50).unwrap();
        assert_eq!(a, b);
    }
}
