//! Lab 10-01 — Micro-batch window aggregation
//! Failure modes: empty-batch · window-zero · over-cap

#[derive(Debug, Clone)]
pub struct MicroBatch {
    pub items: Vec<String>,
    pub opened_at: u64,
    pub max_items: usize,
    pub max_ms: u64,
}

impl MicroBatch {
    pub fn new(now: u64, max_items: usize, max_ms: u64) -> Result<Self, &'static str> {
        if max_items == 0 || max_ms == 0 { return Err("window-zero"); }
        Ok(Self { items: Vec::new(), opened_at: now, max_items, max_ms })
    }
    pub fn push(&mut self, item: &str, now: u64) -> Result<Option<Vec<String>>, &'static str> {
        if item.is_empty() { return Err("empty-item"); }
        if now < self.opened_at { return Err("clock-regress"); }
        self.items.push(item.into());
        if self.items.len() >= self.max_items || now.saturating_sub(self.opened_at) >= self.max_ms {
            let out = std::mem::take(&mut self.items);
            self.opened_at = now;
            return Ok(Some(out));
        }
        Ok(None)
    }
    pub fn flush(&mut self, now: u64) -> Result<Vec<String>, &'static str> {
        if self.items.is_empty() { return Err("empty-batch"); }
        let out = std::mem::take(&mut self.items);
        self.opened_at = now;
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn size_and_time_flush() {
        let mut b = MicroBatch::new(0, 2, 100).unwrap();
        assert!(b.push("a", 1).unwrap().is_none());
        assert_eq!(b.push("b", 2).unwrap().unwrap(), vec!["a","b"]);
        b.push("c", 3).unwrap();
        assert_eq!(b.push("d", 200).unwrap().unwrap().len(), 2);
    }
    #[test]
    fn rejects() {
        assert_eq!(MicroBatch::new(0, 0, 10).err(), Some("window-zero"));
        let mut b = MicroBatch::new(0, 3, 50).unwrap();
        assert_eq!(b.flush(1), Err("empty-batch"));
    }
}
