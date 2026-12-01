//! Lab 16-02 — Partial outage degrade
//!
//! **WHY:** Partial outages need degrade paths — fail open/closed deliberately.
//! **WORKED EXAMPLE:** primary fails → fallback value; metric records degrade.
//! **HARD MODE:** Wipe; add circuit breaker; teach fail-open vs fail-closed.

pub struct DegradingClient {
    pub degrades: usize,
}

impl Default for DegradingClient {
    fn default() -> Self { Self::new() }
}

impl DegradingClient {
    pub fn new() -> Self { Self { degrades: 0 } }
    pub fn call<T, P, F>(&mut self, primary: P, fallback: F) -> T
    where
        P: FnOnce() -> Result<T, ()>,
        F: FnOnce() -> T,
    {
        match primary() {
            Ok(v) => v,
            Err(()) => {
                self.degrades += 1;
                fallback()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn degrade() {
        let mut c = DegradingClient::new();
        assert_eq!(c.call(|| Err(()), || "cached".to_string()), "cached");
        assert_eq!(c.degrades, 1);
        assert_eq!(c.call(|| Ok("live".to_string()), || "cached".to_string()), "live");
    }
}

