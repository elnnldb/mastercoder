//! Lab 07-01 — Bulkhead semaphore admission
//! Failure modes: zero-pool · full · release-overflow

#[derive(Debug)]
pub struct Bulkhead { pub cap: u32, pub in_use: u32 }

impl Bulkhead {
    pub fn new(cap: u32) -> Result<Self, &'static str> {
        if cap == 0 { return Err("zero-pool"); }
        Ok(Self { cap, in_use: 0 })
    }
    pub fn admit(&mut self) -> Result<(), &'static str> {
        if self.in_use >= self.cap { return Err("full"); }
        self.in_use += 1;
        Ok(())
    }
    pub fn release(&mut self) -> Result<(), &'static str> {
        if self.in_use == 0 { return Err("release-overflow"); }
        self.in_use -= 1;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn admits() {
        let mut b = Bulkhead::new(2).unwrap();
        b.admit().unwrap();
        b.admit().unwrap();
        assert_eq!(b.admit(), Err("full"));
        b.release().unwrap();
        b.admit().unwrap();
    }
}
