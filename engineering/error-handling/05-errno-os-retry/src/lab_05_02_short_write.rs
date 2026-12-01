//! Lab 05-02 — Short write accumulate
//!
//! **WHY:** TCP/files often write partial buffers; ignoring short writes corrupts frames.
//! **WORKED EXAMPLE:** Accumulate until len or fatal/EAGAIN policy.
//! **HARD MODE:** Rebuild; progress-zero with EAGAIN respects wait budget.
//!
//! Failure modes: ignore-short-write · spin-on-eagain · overflow-cursor

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteEvent {
    Wrote(usize),
    Eagain,
    Fatal,
}

pub fn write_all(buf_len: usize, events: &[WriteEvent], max_eagain: u32) -> Result<usize, &'static str> {
    if buf_len == 0 {
        return Err("empty-buf");
    }
    let mut off = 0usize;
    let mut eagain = 0u32;
    for ev in events {
        if off >= buf_len {
            break;
        }
        match *ev {
            WriteEvent::Wrote(0) => return Err("zero-write"),
            WriteEvent::Wrote(n) => {
                let room = buf_len - off;
                let n = n.min(room);
                off = off.saturating_add(n);
                eagain = 0;
            }
            WriteEvent::Eagain => {
                eagain += 1;
                if eagain > max_eagain {
                    return Err("eagain-budget");
                }
            }
            WriteEvent::Fatal => return Err("fatal-write"),
        }
    }
    if off < buf_len {
        return Err("incomplete-write");
    }
    Ok(off)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accumulates_short_writes() {
        let ev = [
            WriteEvent::Wrote(3),
            WriteEvent::Wrote(2),
            WriteEvent::Wrote(5),
        ];
        assert_eq!(write_all(10, &ev, 2).unwrap(), 10);
    }

    #[test]
    fn eagain_budget() {
        let ev = [
            WriteEvent::Wrote(1),
            WriteEvent::Eagain,
            WriteEvent::Eagain,
            WriteEvent::Eagain,
        ];
        assert_eq!(write_all(4, &ev, 2), Err("eagain-budget"));
    }

    #[test]
    fn incomplete_and_fatal() {
        assert_eq!(write_all(5, &[WriteEvent::Wrote(2)], 1), Err("incomplete-write"));
        assert_eq!(
            write_all(5, &[WriteEvent::Wrote(1), WriteEvent::Fatal], 1),
            Err("fatal-write")
        );
    }
}
