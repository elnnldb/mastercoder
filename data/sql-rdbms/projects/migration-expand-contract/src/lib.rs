//! Expand/contract migration phase gate.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase { Expand, Backfill, Contract }

#[derive(Debug, Clone)]
pub struct Migration {
    pub phase: Phase,
    pub dual_write: bool,
    pub backfill_done: bool,
    pub readers_on_new: bool,
}

impl Migration {
    pub fn advance(&mut self) -> Result<Phase, &'static str> {
        match self.phase {
            Phase::Expand => {
                if !self.dual_write { return Err("need-dual-write"); }
                self.phase = Phase::Backfill;
            }
            Phase::Backfill => {
                if !self.backfill_done { return Err("backfill-incomplete"); }
                if !self.readers_on_new { return Err("readers-not-cutover"); }
                self.phase = Phase::Contract;
            }
            Phase::Contract => return Err("already-contracted"),
        }
        Ok(self.phase)
    }

    pub fn can_drop_old(&self) -> bool {
        matches!(self.phase, Phase::Contract) && self.backfill_done && self.readers_on_new
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn happy_path() {
        let mut m = Migration { phase: Phase::Expand, dual_write: true, backfill_done: false, readers_on_new: false };
        assert_eq!(m.advance().unwrap(), Phase::Backfill);
        m.backfill_done = true;
        m.readers_on_new = true;
        assert_eq!(m.advance().unwrap(), Phase::Contract);
        assert!(m.can_drop_old());
    }

    #[test]
    fn gates() {
        let mut m = Migration { phase: Phase::Expand, dual_write: false, backfill_done: false, readers_on_new: false };
        assert_eq!(m.advance(), Err("need-dual-write"));
    }
}
