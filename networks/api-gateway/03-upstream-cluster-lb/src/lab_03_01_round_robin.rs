//! Lab 03-01 — Round-robin upstream pick
//!
//! **WHY:** Spread traffic evenly across healthy endpoints.
//! **WORKED EXAMPLE:** Cursor-based RR.
//! **HARD MODE:** Wipe; rebuild RR picker.

#[derive(Debug)]
pub struct RoundRobin {
    endpoints: Vec<&'static str>,
    next: usize,
}

impl RoundRobin {
    pub fn new(endpoints: Vec<&'static str>) -> Self {
        assert!(!endpoints.is_empty());
        Self { endpoints, next: 0 }
    }

    pub fn pick(&mut self) -> &'static str {
        let ep = self.endpoints[self.next % self.endpoints.len()];
        self.next = self.next.wrapping_add(1);
        ep
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cycles_evenly() {
        let mut rr = RoundRobin::new(vec!["a", "b", "c"]);
        assert_eq!(rr.pick(), "a");
        assert_eq!(rr.pick(), "b");
        assert_eq!(rr.pick(), "c");
        assert_eq!(rr.pick(), "a");
    }
}
