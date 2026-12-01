//! Lab 10-01 — Fail-fast multi-op aggregation
//!
//! **WHY:** Partial commits without a policy leave dirty state.
//! **WORKED EXAMPLE:** Transactional steps; first Err aborts and reports index.
//! **HARD MODE:** Rebuild; empty plan rejected.
//!
//! Failure modes: continue-after-fail · empty-plan · index-oob

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepFail {
    pub index: usize,
    pub code: String,
}

pub fn run_fail_fast(steps: &[Result<(), &str>]) -> Result<usize, StepFail> {
    if steps.is_empty() {
        return Err(StepFail {
            index: 0,
            code: "empty-plan".into(),
        });
    }
    for (i, s) in steps.iter().enumerate() {
        if let Err(code) = s {
            if code.is_empty() {
                return Err(StepFail {
                    index: i,
                    code: "empty-code".into(),
                });
            }
            return Err(StepFail {
                index: i,
                code: (*code).into(),
            });
        }
    }
    Ok(steps.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_ok() {
        assert_eq!(run_fail_fast(&[Ok(()), Ok(())]).unwrap(), 2);
    }

    #[test]
    fn stops_at_first_err() {
        let err = run_fail_fast(&[Ok(()), Err("disk"), Err("net")]).unwrap_err();
        assert_eq!(err.index, 1);
        assert_eq!(err.code, "disk");
    }

    #[test]
    fn empty_plan() {
        assert_eq!(run_fail_fast(&[]).unwrap_err().code, "empty-plan");
    }
}
