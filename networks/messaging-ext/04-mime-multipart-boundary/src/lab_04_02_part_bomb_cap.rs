//! Lab 04-02 — MIME part / nesting bomb cap
//!
//! **WHY:** Nested multipart bombs exhaust parsers; enforce hard caps.
//! **WORKED EXAMPLE:** Count parts + depth; fail-closed past limits.
//! **HARD MODE:** Wipe; rebuild defensive counter.

pub const MAX_PARTS: usize = 8;
pub const MAX_DEPTH: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BombError {
    TooManyParts,
    TooDeep,
}

#[derive(Debug, Default)]
pub struct MimeBudget {
    pub parts: usize,
    pub depth: usize,
}

impl MimeBudget {
    pub fn enter_part(&mut self) -> Result<(), BombError> {
        self.parts = self.parts.saturating_add(1);
        if self.parts > MAX_PARTS {
            return Err(BombError::TooManyParts);
        }
        Ok(())
    }

    pub fn push_nest(&mut self) -> Result<(), BombError> {
        self.depth = self.depth.saturating_add(1);
        if self.depth > MAX_DEPTH {
            return Err(BombError::TooDeep);
        }
        Ok(())
    }

    pub fn pop_nest(&mut self) {
        self.depth = self.depth.saturating_sub(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_within_budget() {
        let mut b = MimeBudget::default();
        b.push_nest().unwrap();
        b.enter_part().unwrap();
        b.enter_part().unwrap();
        b.pop_nest();
        assert_eq!(b.parts, 2);
        assert_eq!(b.depth, 0);
    }

    #[test]
    fn caps_parts_and_depth() {
        let mut b = MimeBudget::default();
        for _ in 0..MAX_PARTS {
            b.enter_part().unwrap();
        }
        assert_eq!(b.enter_part(), Err(BombError::TooManyParts));

        let mut b = MimeBudget::default();
        for _ in 0..MAX_DEPTH {
            b.push_nest().unwrap();
        }
        assert_eq!(b.push_nest(), Err(BombError::TooDeep));
    }
}
