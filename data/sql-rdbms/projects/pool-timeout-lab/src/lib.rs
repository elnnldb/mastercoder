//! Connection pool acquire with timeout and waiters.

use std::collections::VecDeque;

#[derive(Debug)]
pub struct Pool {
    pub free: u32,
    pub max: u32,
    pub waiters: VecDeque<u64>, // request ids
}

impl Pool {
    pub fn new(max: u32) -> Result<Self, &'static str> {
        if max == 0 { return Err("zero-max"); }
        Ok(Self { free: max, max, waiters: VecDeque::new() })
    }

    pub fn try_acquire(&mut self, req: u64, now: u64, deadline: u64) -> Result<(), &'static str> {
        if now > deadline { return Err("timeout"); }
        if self.free > 0 {
            self.free -= 1;
            return Ok(());
        }
        if !self.waiters.contains(&req) {
            self.waiters.push_back(req);
        }
        Err("would-wait")
    }

    pub fn release(&mut self) {
        if let Some(_req) = self.waiters.pop_front() {
            // transferred to waiter conceptually — still occupied
        } else if self.free < self.max {
            self.free += 1;
        }
    }

    pub fn acquire_or_timeout(&mut self, req: u64, now: u64, deadline: u64) -> Result<(), &'static str> {
        match self.try_acquire(req, now, deadline) {
            Ok(()) => Ok(()),
            Err("would-wait") if now >= deadline => Err("timeout"),
            Err(e) => Err(e),
            Ok(_) => unreachable!(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acquire_release() {
        let mut p = Pool::new(1).unwrap();
        assert!(p.try_acquire(1, 0, 10).is_ok());
        assert_eq!(p.try_acquire(2, 1, 10), Err("would-wait"));
        p.release();
        // waiter was queued; free unchanged until we model handoff — release with waiter keeps slot used
        assert_eq!(p.free, 0);
    }

    #[test]
    fn timeout() {
        let mut p = Pool::new(1).unwrap();
        p.try_acquire(1, 0, 5).unwrap();
        assert_eq!(p.try_acquire(2, 6, 5), Err("timeout"));
    }
}
