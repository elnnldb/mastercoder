//! Lab 20-01 — Cancel token
//!
//! # Learn the hard way
//!
//! A bare AtomicBool works for one worker. Production needs parent→child
//! propagation and a wait that unblocks when cancelled (no busy spin).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

#[derive(Clone)]
pub struct CancelToken {
    inner: Arc<Inner>,
}

struct Inner {
    cancelled: AtomicBool,
    parent: Option<CancelToken>,
    pair: Mutex<()>,
    cv: Condvar,
}

impl CancelToken {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(Inner {
                cancelled: AtomicBool::new(false),
                parent: None,
                pair: Mutex::new(()),
                cv: Condvar::new(),
            }),
        }
    }

    /// Child is cancelled when it or any ancestor is cancelled.
    pub fn child(&self) -> Self {
        Self {
            inner: Arc::new(Inner {
                cancelled: AtomicBool::new(false),
                parent: Some(self.clone()),
                pair: Mutex::new(()),
                cv: Condvar::new(),
            }),
        }
    }

    pub fn cancel(&self) {
        self.inner.cancelled.store(true, Ordering::SeqCst);
        self.inner.cv.notify_all();
    }

    pub fn is_cancelled(&self) -> bool {
        if self.inner.cancelled.load(Ordering::SeqCst) {
            return true;
        }
        self.inner
            .parent
            .as_ref()
            .map(|p| p.is_cancelled())
            .unwrap_or(false)
    }

    /// Block until cancelled or `timeout` elapses. Returns true if cancelled.
    /// Polls ancestors so parent cancel is observed even without a shared Condvar.
    pub fn wait_timeout(&self, timeout: Duration) -> bool {
        use std::time::Instant;
        let deadline = Instant::now() + timeout;
        while !self.is_cancelled() {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                break;
            }
            let slice = remaining.min(Duration::from_millis(20));
            let guard = self.inner.pair.lock().expect("cancel lock");
            let (_g, _) = self
                .inner
                .cv
                .wait_timeout_while(guard, slice, |_| {
                    !self.inner.cancelled.load(Ordering::SeqCst)
                })
                .expect("cancel wait");
        }
        self.is_cancelled()
    }
}

impl Default for CancelToken {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;
    use std::time::Instant;

    #[test]
    fn parent_cancels_child() {
        let root = CancelToken::new();
        let child = root.child();
        assert!(!child.is_cancelled());
        root.cancel();
        assert!(root.is_cancelled());
        assert!(child.is_cancelled());
    }

    #[test]
    fn child_cancel_does_not_cancel_parent() {
        let root = CancelToken::new();
        let child = root.child();
        child.cancel();
        assert!(child.is_cancelled());
        assert!(!root.is_cancelled());
    }

    #[test]
    fn wait_unblocks_on_cancel() {
        let token = CancelToken::new();
        let t2 = token.clone();
        let start = Instant::now();
        let h = thread::spawn(move || {
            thread::sleep(Duration::from_millis(30));
            t2.cancel();
        });
        assert!(token.wait_timeout(Duration::from_secs(2)));
        h.join().unwrap();
        assert!(start.elapsed() < Duration::from_secs(1));
    }
}
