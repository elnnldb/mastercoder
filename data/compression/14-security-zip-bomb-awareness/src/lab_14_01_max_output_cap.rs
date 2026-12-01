//! Lab 14-01 — Hard max output bytes for inflate-like expansion

#[derive(Debug)]
pub struct CapGuard {
    pub max_out: usize,
    pub written: usize,
}

impl CapGuard {
    pub fn new(max_out: usize) -> Self {
        Self { max_out, written: 0 }
    }

    pub fn allow(&mut self, n: usize) -> Result<(), &'static str> {
        if self.written.saturating_add(n) > self.max_out {
            return Err("max_out exceeded");
        }
        self.written += n;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caps() {
        let mut g = CapGuard::new(10);
        g.allow(6).unwrap();
        assert!(g.allow(5).is_err());
        g.allow(4).unwrap();
    }
}
