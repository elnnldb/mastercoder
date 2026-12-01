//! Lab 05-01 — EINTR retry loop
//!
//! **WHY:** Signal interruptions make naïve single-shot I/O flaky in prod.
//! **WORKED EXAMPLE:** Host read that retries EINTR until budget.
//! **HARD MODE:** Cap retries; other errno fails immediately.
//!
//! Failure modes: infinite-eintr · ignore-fatal-errno · budget-zero

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Errno {
    Eintr,
    Eagain,
    Eio,
    Epipe,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IoErr {
    InterruptedBudget,
    Fatal(Errno),
    EmptyBuf,
}

pub fn read_once(seq: &mut Vec<Result<usize, Errno>>) -> Result<usize, Errno> {
    if seq.is_empty() {
        return Err(Errno::Eio);
    }
    seq.remove(0)
}

pub fn read_full(seq: &mut Vec<Result<usize, Errno>>, max_eintr: u32) -> Result<usize, IoErr> {
    if max_eintr == 0 {
        return Err(IoErr::InterruptedBudget);
    }
    let mut eintr = 0u32;
    loop {
        match read_once(seq) {
            Ok(0) => return Err(IoErr::EmptyBuf),
            Ok(n) => return Ok(n),
            Err(Errno::Eintr) => {
                eintr += 1;
                if eintr > max_eintr {
                    return Err(IoErr::InterruptedBudget);
                }
            }
            Err(e) => return Err(IoErr::Fatal(e)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retries_eintr_then_ok() {
        let mut seq = vec![Err(Errno::Eintr), Err(Errno::Eintr), Ok(4)];
        assert_eq!(read_full(&mut seq, 3).unwrap(), 4);
    }

    #[test]
    fn budget_exhausted() {
        let mut seq = vec![Err(Errno::Eintr), Err(Errno::Eintr), Err(Errno::Eintr)];
        assert_eq!(read_full(&mut seq, 2), Err(IoErr::InterruptedBudget));
    }

    #[test]
    fn fatal_immediate() {
        let mut seq = vec![Err(Errno::Eintr), Err(Errno::Epipe)];
        assert_eq!(read_full(&mut seq, 5), Err(IoErr::Fatal(Errno::Epipe)));
    }
}
