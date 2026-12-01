//! Lab 12-02 — Cancellation as Err (not Ok)
//!
//! **WHY:** Treating cancel as success hides abandoned work in metrics.
//! **WORKED EXAMPLE:** Token check returns dedicated Cancelled error.
//! **HARD MODE:** Distinguishes timeout vs cancel vs success.
//!
//! Failure modes: cancel-as-ok · timeout-as-cancel · stale-token

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Token {
    pub cancelled: bool,
    pub generation: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunErr {
    Cancelled,
    Timeout,
    StaleToken,
}

pub fn run_step(token: Token, live_gen: u64, timed_out: bool) -> Result<&'static str, RunErr> {
    if token.generation != live_gen {
        return Err(RunErr::StaleToken);
    }
    if token.cancelled {
        return Err(RunErr::Cancelled);
    }
    if timed_out {
        return Err(RunErr::Timeout);
    }
    Ok("ok")
}

pub fn metric_label(err: &RunErr) -> &'static str {
    match err {
        RunErr::Cancelled => "cancelled",
        RunErr::Timeout => "timeout",
        RunErr::StaleToken => "stale_token",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn success() {
        assert_eq!(
            run_step(Token { cancelled: false, generation: 2 }, 2, false).unwrap(),
            "ok"
        );
    }

    #[test]
    fn cancel_and_timeout_distinct() {
        assert_eq!(
            run_step(Token { cancelled: true, generation: 1 }, 1, false),
            Err(RunErr::Cancelled)
        );
        assert_eq!(
            run_step(Token { cancelled: false, generation: 1 }, 1, true),
            Err(RunErr::Timeout)
        );
        assert_eq!(metric_label(&RunErr::Cancelled), "cancelled");
    }

    #[test]
    fn stale_token() {
        assert_eq!(
            run_step(Token { cancelled: false, generation: 1 }, 9, false),
            Err(RunErr::StaleToken)
        );
    }
}
