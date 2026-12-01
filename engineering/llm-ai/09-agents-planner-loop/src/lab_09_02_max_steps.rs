//! Lab 09-02 — Max steps abort
//!
//! **WHY:** Agent loops must hard-stop to bound cost and runaway tools.
//! **WORKED EXAMPLE:** Step counter with abort.
//! **HARD MODE:** Wipe; rebuild StepBudget.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepBudget {
    pub max_steps: usize,
    pub steps: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepResult {
    Continue,
    Abort,
}

impl StepBudget {
    pub fn new(max_steps: usize) -> Self {
        Self {
            max_steps,
            steps: 0,
        }
    }

    pub fn tick(&mut self) -> StepResult {
        if self.steps >= self.max_steps {
            return StepResult::Abort;
        }
        self.steps += 1;
        if self.steps >= self.max_steps {
            StepResult::Abort
        } else {
            StepResult::Continue
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aborts_at_max() {
        let mut b = StepBudget::new(3);
        assert_eq!(b.tick(), StepResult::Continue);
        assert_eq!(b.tick(), StepResult::Continue);
        assert_eq!(b.tick(), StepResult::Abort);
        assert_eq!(b.tick(), StepResult::Abort);
    }

    #[test]
    fn zero_max_aborts_immediately() {
        let mut b = StepBudget::new(0);
        assert_eq!(b.tick(), StepResult::Abort);
    }
}
