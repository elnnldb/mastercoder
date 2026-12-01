//! Lab 10-02 — Best-effort aggregation report
//!
//! **WHY:** Fan-out deletes/notifications often must continue after one failure.
//! **WORKED EXAMPLE:** Collect successes + errors with success-ratio gate.
//! **HARD MODE:** Ratio below threshold fails closed for the batch SLO.
//!
//! Failure modes: silent-all-fail · ratio-bypass · overflow-count

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EffortReport {
    pub ok: u32,
    pub err: u32,
    pub errors: Vec<String>,
}

pub fn best_effort(results: &[Result<(), &str>], min_success_bps: u32) -> Result<EffortReport, &'static str> {
    // min_success_bps: basis points (10000 = 100%)
    if results.is_empty() {
        return Err("empty-batch");
    }
    if min_success_bps > 10_000 {
        return Err("bad-threshold");
    }
    let mut ok = 0u32;
    let mut err = 0u32;
    let mut errors = Vec::new();
    for r in results {
        match r {
            Ok(()) => ok = ok.saturating_add(1),
            Err(e) => {
                err = err.saturating_add(1);
                errors.push((*e).into());
            }
        }
    }
    let total = ok.saturating_add(err);
    let bps = (ok as u64 * 10_000 / total as u64) as u32;
    if bps < min_success_bps {
        return Err("below-success-ratio");
    }
    Ok(EffortReport { ok, err, errors })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meets_ratio() {
        let r = best_effort(&[Ok(()), Ok(()), Err("x")], 5000).unwrap();
        assert_eq!(r.ok, 2);
        assert_eq!(r.err, 1);
    }

    #[test]
    fn below_ratio_closed() {
        assert_eq!(
            best_effort(&[Ok(()), Err("a"), Err("b")], 9000),
            Err("below-success-ratio")
        );
    }

    #[test]
    fn empty_closed() {
        assert_eq!(best_effort(&[], 1), Err("empty-batch"));
    }
}
