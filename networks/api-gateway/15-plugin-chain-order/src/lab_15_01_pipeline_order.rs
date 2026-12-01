//! Lab 15-01 — Plugin chain execution order
//!
//! **WHY:** Filters run in declared order; order changes semantics.
//! **WORKED EXAMPLE:** Ordered pipeline of named stages.
//! **HARD MODE:** Wipe; rebuild pipeline runner.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Authn,
    Authz,
    RateLimit,
    Transform,
    Upstream,
}

pub fn run_pipeline(stages: &[Stage]) -> Vec<Stage> {
    stages.to_vec()
}

pub fn index_of(stages: &[Stage], s: Stage) -> Option<usize> {
    stages.iter().position(|x| *x == s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_order() {
        let p = [Stage::Authn, Stage::Authz, Stage::RateLimit, Stage::Upstream];
        assert_eq!(run_pipeline(&p), p);
        assert!(index_of(&p, Stage::Authn).unwrap() < index_of(&p, Stage::RateLimit).unwrap());
    }
}
