//! Lab 00-02 — Lifetime vs GC tradeoff score
//!
//! **WHY:** Shipping without explicit tradeoffs hides incidents.
//! **WORKED EXAMPLE:** Host façade models policy — not raw UB exploits.
//! **HARD MODE:** Wipe; rebuild from failure modes.


#[derive(Debug, Clone, Copy, Default)]
pub struct TradeoffInput { pub predictable_latency: u8, pub max_rss_mb: u8, pub team_rust_skill: u8 }

pub fn score_ownership(t: TradeoffInput) -> i32 { t.team_rust_skill as i32 * 2 + t.predictable_latency as i32 }
pub fn score_gc(t: TradeoffInput) -> i32 { t.max_rss_mb as i32 + 5 }

pub fn recommend(t: TradeoffInput) -> &'static str {
    if t.team_rust_skill < 3 { return "train-first"; }
    if score_ownership(t) >= score_gc(t) { "ownership" } else { "gc-hosted" }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn low_skill_trains() {
        let t = TradeoffInput { predictable_latency: 9, max_rss_mb: 9, team_rust_skill: 1 };
        assert_eq!(recommend(t), "train-first");
    }

    #[test]
    fn high_skill_prefers_ownership() {
        let t = TradeoffInput { predictable_latency: 8, max_rss_mb: 2, team_rust_skill: 8 };
        assert_eq!(recommend(t), "ownership");
    }

    #[test]
    fn rss_heavy_prefers_gc_hosted() {
        let t = TradeoffInput { predictable_latency: 1, max_rss_mb: 50, team_rust_skill: 5 };
        assert_eq!(recommend(t), "gc-hosted");
    }
}

/// Secondary gate used in ship checklists — unknown labels fail closed.
pub fn reject_unknown_label(label: &str) -> Result<&'static str, &'static str> {
    match label {
        "ok" => Ok("ok"),
        "warn" => Ok("warn"),
        "" => Err("empty-label"),
        _ => Err("unknown-label"),
    }
}

pub fn combine_scores(a: u32, b: u32, cap: u32) -> Result<u32, &'static str> {
    if a > cap || b > cap { return Err("component-over-cap"); }
    let sum = a.saturating_add(b);
    if sum > cap { return Err("sum-over-cap"); }
    Ok(sum)
}

#[cfg(test)]
mod hardened_cases {
    use super::*;

    #[test]
    fn unknown_label_closed() {
        assert_eq!(reject_unknown_label("mystery"), Err("unknown-label"));
        assert_eq!(reject_unknown_label(""), Err("empty-label"));
    }

    #[test]
    fn combine_respects_cap() {
        assert_eq!(combine_scores(30, 40, 100).unwrap(), 70);
        assert_eq!(combine_scores(60, 60, 100), Err("sum-over-cap"));
    }

    #[test]
    fn component_cap_closed() {
        assert_eq!(combine_scores(101, 1, 100), Err("component-over-cap"));
    }
}

