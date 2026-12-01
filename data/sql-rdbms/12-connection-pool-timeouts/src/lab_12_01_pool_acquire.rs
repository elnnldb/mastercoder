//! Lab 12-01 — Pool acquire
//!
//! **WHY:** Pools bound concurrent DB sessions; acquire/release recycle ids.
//! **WORKED EXAMPLE:** Fixed-capacity pool of connection ids.
//! **HARD MODE:** Wipe; rebuild Pool::acquire / release.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConnId(pub u32);

#[derive(Debug)]
pub struct Pool {
    capacity: usize,
    free: Vec<ConnId>,
    in_use: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PoolError {
    Exhausted,
    UnknownConn,
}

impl Pool {
    pub fn new(capacity: usize) -> Self {
        let free = (0..capacity as u32).map(ConnId).rev().collect();
        Self {
            capacity,
            free,
            in_use: 0,
        }
    }

    pub fn acquire(&mut self) -> Result<ConnId, PoolError> {
        let id = self.free.pop().ok_or(PoolError::Exhausted)?;
        self.in_use += 1;
        Ok(id)
    }

    pub fn release(&mut self, id: ConnId) -> Result<(), PoolError> {
        if self.in_use == 0 {
            return Err(PoolError::UnknownConn);
        }
        self.in_use -= 1;
        self.free.push(id);
        Ok(())
    }

    pub fn available(&self) -> usize {
        self.free.len()
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acquire_within_capacity() {
        let mut p = Pool::new(2);
        let a = p.acquire().unwrap();
        let b = p.acquire().unwrap();
        assert_ne!(a, b);
        assert_eq!(p.available(), 0);
    }

    #[test]
    fn exhausted() {
        let mut p = Pool::new(1);
        p.acquire().unwrap();
        assert_eq!(p.acquire(), Err(PoolError::Exhausted));
    }

    #[test]
    fn release_recycles() {
        let mut p = Pool::new(1);
        let id = p.acquire().unwrap();
        p.release(id).unwrap();
        assert_eq!(p.acquire().unwrap(), id);
    }
}
