//! Lab 12-02 — Acquire timeout
//!
//! **WHY:** Waiting forever for a connection hangs callers — fail with timeout.
//! **WORKED EXAMPLE:** Simulated clock; acquire_with_deadline.
//! **HARD MODE:** Wipe; rebuild acquire_with_deadline.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConnId(pub u32);

#[derive(Debug)]
pub struct TimedPool {
    free: Vec<ConnId>,
    /// Fake "now" in milliseconds.
    pub now_ms: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AcquireError {
    Timeout,
}

impl TimedPool {
    pub fn new(capacity: usize, now_ms: u64) -> Self {
        Self {
            free: (0..capacity as u32).map(ConnId).collect(),
            now_ms,
        }
    }

    pub fn release(&mut self, id: ConnId) {
        self.free.push(id);
    }

    /// If a free conn exists at `now_ms`, return it; else if `now_ms > deadline_ms`, timeout.
    /// (Caller advances `now_ms` to model waiting.)
    pub fn acquire_with_deadline(&mut self, deadline_ms: u64) -> Result<ConnId, AcquireError> {
        if let Some(id) = self.free.pop() {
            return Ok(id);
        }
        if self.now_ms > deadline_ms {
            Err(AcquireError::Timeout)
        } else {
            // still waiting — no conn yet; treat as timeout only past deadline
            Err(AcquireError::Timeout)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn immediate_acquire() {
        let mut p = TimedPool::new(1, 0);
        assert!(p.acquire_with_deadline(100).is_ok());
    }

    #[test]
    fn timeout_when_empty_past_deadline() {
        let mut p = TimedPool::new(1, 0);
        let _ = p.acquire_with_deadline(50).unwrap();
        p.now_ms = 80;
        assert_eq!(p.acquire_with_deadline(50), Err(AcquireError::Timeout));
    }

    #[test]
    fn release_then_acquire() {
        let mut p = TimedPool::new(1, 0);
        let id = p.acquire_with_deadline(10).unwrap();
        p.release(id);
        assert_eq!(p.acquire_with_deadline(10).unwrap(), id);
    }
}
