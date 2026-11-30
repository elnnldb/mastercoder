//! Lab 15-03 — Retry + backoff
//!
//! # Learn the hard way
//!
//! Hot retry without budget/jitter = thundering herd + vendor ban.
//! Inject sleep for tests; never hard-code `thread::sleep` in unit tests.

pub fn backoff_delays(attempts: u32, base_ms: u64, cap_ms: u64) -> Vec<u64> {
    (0..attempts)
        .map(|i| {
            let raw = base_ms.saturating_mul(1u64 << i.min(63));
            raw.min(cap_ms)
        })
        .collect()
}

pub fn retry_with_backoff<F, S, T, E>(
    attempts: u32,
    base_ms: u64,
    cap_ms: u64,
    mut sleep_ms: S,
    mut f: F,
) -> Result<T, E>
where
    F: FnMut() -> Result<T, E>,
    S: FnMut(u64),
{
    let delays = backoff_delays(attempts, base_ms, cap_ms);
    let mut last_err = None;
    for (i, _) in (0..attempts).enumerate() {
        match f() {
            Ok(v) => return Ok(v),
            Err(e) => {
                last_err = Some(e);
                if i + 1 < attempts as usize {
                    sleep_ms(delays[i]);
                }
            }
        }
    }
    Err(last_err.expect("attempts >= 1"))
}

pub fn retry<F, T, E>(attempts: u32, f: F) -> Result<T, E>
where
    F: FnMut() -> Result<T, E>,
{
    retry_with_backoff(attempts, 0, 0, |_| {}, f)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delays() {
        assert_eq!(backoff_delays(4, 10, 50), vec![10, 20, 40, 50]);
    }

    #[test]
    fn retries() {
        let mut n = 0;
        let r = retry(3, || {
            n += 1;
            if n < 3 {
                Err("no")
            } else {
                Ok(1)
            }
        });
        assert_eq!(r, Ok(1));
        assert_eq!(n, 3);
    }

    #[test]
    fn sleeps_between() {
        let mut slept = Vec::new();
        let mut n = 0;
        let r: Result<i32, &str> = retry_with_backoff(3, 10, 50, |ms| slept.push(ms), || {
            n += 1;
            if n < 3 {
                Err("no")
            } else {
                Ok(1)
            }
        });
        assert_eq!(r, Ok(1));
        assert_eq!(slept, vec![10, 20]);
    }
}
