//! Lab 15-01 — Flaky link retry
//!
//! **WHY:** Field links flap — bounded retries with backoff beat tight loops.
//! **WORKED EXAMPLE:** succeeds on 3rd attempt; records tries.
//! **HARD MODE:** Wipe; add jitter; teach offline buffer interaction.

pub fn retry_link<T, F: FnMut() -> Result<T, ()>>(mut fn_: F, attempts: usize) -> Result<T, ()> {
    let mut last = Err(());
    for _ in 0..attempts {
        match fn_() {
            Ok(v) => return Ok(v),
            Err(()) => last = Err(()),
        }
    }
    last
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn retry() {
        let mut n = 0;
        assert_eq!(
            retry_link(|| { n += 1; if n < 3 { Err(()) } else { Ok("ok") } }, 3).unwrap(),
            "ok"
        );
        assert!(retry_link(|| Err::<(), ()>(()), 2).is_err());
    }
}

