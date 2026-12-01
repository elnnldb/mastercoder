//! Lab 05-02 — Async façade sketch
//!
//! **WHY:** Dual sync/async APIs should share policy (retries, auth) while
//! differing only in execution. This lab sketches poll-style futures without tokio.
//! **WORKED EXAMPLE:** AsyncOp state machine completing in N polls.
//! **HARD MODE:** rebuild; explain why not to block inside async.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Poll<T> {
    Ready(T),
    Pending,
}

#[derive(Debug)]
pub struct AsyncGet {
    remaining_polls: u32,
    body: String,
}

impl AsyncGet {
    pub fn new(body: impl Into<String>, polls_until_ready: u32) -> Self {
        Self {
            remaining_polls: polls_until_ready,
            body: body.into(),
        }
    }

    pub fn poll(&mut self) -> Poll<String> {
        if self.remaining_polls == 0 {
            Poll::Ready(self.body.clone())
        } else {
            self.remaining_polls -= 1;
            Poll::Pending
        }
    }
}

pub fn block_on<F: FnMut() -> Poll<String>>(mut poll_fn: F) -> String {
    loop {
        match poll_fn() {
            Poll::Ready(v) => return v,
            Poll::Pending => continue,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn completes_after_polls() {
        let mut op = AsyncGet::new("ok", 2);
        assert_eq!(op.poll(), Poll::Pending);
        assert_eq!(op.poll(), Poll::Pending);
        assert_eq!(op.poll(), Poll::Ready("ok".into()));
    }

    #[test]
    fn block_on_drives_to_completion() {
        let mut op = AsyncGet::new("done", 3);
        let v = block_on(|| op.poll());
        assert_eq!(v, "done");
    }
}
