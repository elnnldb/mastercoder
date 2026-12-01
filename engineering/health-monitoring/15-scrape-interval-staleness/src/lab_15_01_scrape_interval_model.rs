//! Lab 15-01 — Scrape interval model
//!
//! **WHY:** Scrapers expect a cadence; interval drives staleness policy.
//! **WORKED EXAMPLE:** ScrapeTarget with interval_secs.
//! **HARD MODE:** Wipe; rebuild target model.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScrapeTarget {
    pub job: String,
    pub interval_secs: u64,
}

pub fn valid_interval(interval_secs: u64) -> bool {
    interval_secs > 0
}

pub fn next_due(last_scrape_secs: u64, interval_secs: u64) -> u64 {
    last_scrape_secs.saturating_add(interval_secs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_due_adds_interval() {
        assert_eq!(next_due(100, 15), 115);
        assert!(valid_interval(15));
        assert!(!valid_interval(0));
    }
}
