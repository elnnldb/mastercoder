//! Lab 15-02 — Stale metric detection
//!
//! **WHY:** Missing scrapes leave stale series that must be marked.
//! **WORKED EXAMPLE:** stale if age > interval * factor.
//! **HARD MODE:** Wipe; rebuild is_stale.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Freshness {
    Fresh,
    Stale,
}

pub fn is_stale(now_secs: u64, last_scrape_secs: u64, interval_secs: u64, stale_factor: u64) -> Freshness {
    if interval_secs == 0 || stale_factor == 0 {
        return Freshness::Stale;
    }
    let limit = interval_secs.saturating_mul(stale_factor);
    if now_secs.saturating_sub(last_scrape_secs) > limit {
        Freshness::Stale
    } else {
        Freshness::Fresh
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fresh_within_factor() {
        assert_eq!(is_stale(130, 100, 15, 2), Freshness::Fresh);
    }

    #[test]
    fn stale_past_factor() {
        assert_eq!(is_stale(140, 100, 15, 2), Freshness::Stale);
    }
}
