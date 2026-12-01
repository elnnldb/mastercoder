//! Lab 05-01 — Reentrancy guard (NonEntered / Entered)
//!
//! **WHY:** Nested external calls can re-enter before state settles. A status
//! enum blocks a second `enter` while `Entered`.
//! **WORKED EXAMPLE:** enter → ok; nested enter → ReentrantCall; exit → enter ok.
//! **HARD MODE:** Wipe; rebuild GuardStatus + enter/exit with Result.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuardStatus {
    NonEntered,
    Entered,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GuardErr {
    ReentrantCall,
    NotEntered,
}

#[derive(Debug, Clone)]
pub struct Guard {
    status: GuardStatus,
    enter_count: u64,
}

impl Guard {
    pub fn new() -> Self {
        Self {
            status: GuardStatus::NonEntered,
            enter_count: 0,
        }
    }

    pub fn status(&self) -> GuardStatus {
        self.status
    }

    pub fn enter(&mut self) -> Result<(), GuardErr> {
        match self.status {
            GuardStatus::Entered => Err(GuardErr::ReentrantCall),
            GuardStatus::NonEntered => {
                self.status = GuardStatus::Entered;
                self.enter_count = self.enter_count.saturating_add(1);
                Ok(())
            }
        }
    }

    pub fn exit(&mut self) -> Result<(), GuardErr> {
        match self.status {
            GuardStatus::NonEntered => Err(GuardErr::NotEntered),
            GuardStatus::Entered => {
                self.status = GuardStatus::NonEntered;
                Ok(())
            }
        }
    }

    /// Run `f` under the guard; always exits if enter succeeded.
    pub fn with_guard<F, T>(&mut self, f: F) -> Result<T, GuardErr>
    where
        F: FnOnce() -> T,
    {
        self.enter()?;
        let out = f();
        self.exit()?;
        Ok(out)
    }

    pub fn enter_count(&self) -> u64 {
        self.enter_count
    }
}

impl Default for Guard {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enter_exit_lifecycle() {
        let mut g = Guard::new();
        assert_eq!(g.status(), GuardStatus::NonEntered);
        assert!(g.enter().is_ok());
        assert_eq!(g.status(), GuardStatus::Entered);
        assert!(matches!(g.enter(), Err(GuardErr::ReentrantCall)));
        assert!(g.exit().is_ok());
        assert!(g.enter().is_ok());
        assert_eq!(g.enter_count(), 2);
        assert!(g.exit().is_ok());
        assert_eq!(g.with_guard(|| 7).unwrap(), 7);
        assert_eq!(g.enter_count(), 3);
    }

    #[test]
    fn exit_without_enter_fails() {
        let mut g = Guard::new();
        assert!(matches!(g.exit(), Err(GuardErr::NotEntered)));
    }
}
