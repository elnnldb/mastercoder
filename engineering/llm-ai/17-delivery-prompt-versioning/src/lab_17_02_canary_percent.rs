//! Lab 17-02 — Prompt canary percent
//!
//! **WHY:** Roll out new prompt versions to a % of traffic.
//! **WORKED EXAMPLE:** Stable hash of request id → bucket 0..99 → canary if < pct.
//! **HARD MODE:** Wipe; rebuild choose_version.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PromptCanary {
    pub stable_version: String,
    pub canary_version: String,
    pub canary_percent: u8, // 0..=100
}

pub fn bucket(request_id: &str) -> u8 {
    let mut h: u32 = 2166136261;
    for b in request_id.as_bytes() {
        h ^= u32::from(*b);
        h = h.wrapping_mul(16777619);
    }
    (h % 100) as u8
}

pub fn choose_version<'a>(cfg: &'a PromptCanary, request_id: &str) -> &'a str {
    let pct = cfg.canary_percent.min(100);
    if bucket(request_id) < pct {
        &cfg.canary_version
    } else {
        &cfg.stable_version
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_percent_always_stable() {
        let cfg = PromptCanary {
            stable_version: "1.0.0".into(),
            canary_version: "1.1.0".into(),
            canary_percent: 0,
        };
        assert_eq!(choose_version(&cfg, "req-1"), "1.0.0");
        assert_eq!(choose_version(&cfg, "req-2"), "1.0.0");
    }

    #[test]
    fn hundred_percent_always_canary() {
        let cfg = PromptCanary {
            stable_version: "1.0.0".into(),
            canary_version: "1.1.0".into(),
            canary_percent: 100,
        };
        assert_eq!(choose_version(&cfg, "req-1"), "1.1.0");
    }

    #[test]
    fn bucket_stable() {
        assert_eq!(bucket("abc"), bucket("abc"));
        assert!(bucket("xyz") < 100);
    }
}
