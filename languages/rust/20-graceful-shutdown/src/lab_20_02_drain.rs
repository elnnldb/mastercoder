//! Lab 20-02 — Drain after cancel
//!
//! # Learn the hard way
//!
//! Cancel stops *new* work. Drain waits for *in-flight* work to finish.
//! Exiting early is a hard kill in disguise.

use crate::lab_20_01_cancel_token::CancelToken;
use std::sync::{Arc, Mutex};
use std::thread;

pub struct WorkerPool {
    token: CancelToken,
    handles: Mutex<Vec<thread::JoinHandle<()>>>,
    completed: Arc<Mutex<Vec<String>>>,
}

impl WorkerPool {
    pub fn new(token: CancelToken) -> Self {
        Self {
            token,
            handles: Mutex::new(Vec::new()),
            completed: Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub fn token(&self) -> &CancelToken {
        &self.token
    }

    /// Spawn work if not cancelled. Returns false when reject-new is active.
    pub fn spawn_job<F>(&self, name: impl Into<String>, f: F) -> bool
    where
        F: FnOnce() + Send + 'static,
    {
        if self.token.is_cancelled() {
            return false;
        }
        let name = name.into();
        let done = Arc::clone(&self.completed);
        let handle = thread::spawn(move || {
            f();
            done.lock().expect("done lock").push(name);
        });
        self.handles.lock().expect("handles lock").push(handle);
        true
    }

    /// Cancel, then join all in-flight jobs. Returns completed job names.
    pub fn drain(self) -> Vec<String> {
        self.token.cancel();
        let handles = std::mem::take(&mut *self.handles.lock().expect("handles lock"));
        for h in handles {
            h.join().expect("worker panicked");
        }
        let mut names = self.completed.lock().expect("done lock").clone();
        names.sort();
        names
    }

    pub fn completed_snapshot(&self) -> Vec<String> {
        self.completed.lock().expect("done lock").clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[test]
    fn rejects_after_cancel_drains_inflight() {
        let token = CancelToken::new();
        let pool = WorkerPool::new(token);
        assert!(pool.spawn_job("a", || thread::sleep(Duration::from_millis(40))));
        assert!(pool.spawn_job("b", || thread::sleep(Duration::from_millis(40))));
        pool.token().cancel();
        assert!(!pool.spawn_job("c", || {}));
        let start = Instant::now();
        let done = pool.drain();
        assert_eq!(done, vec!["a".to_string(), "b".to_string()]);
        assert!(start.elapsed() < Duration::from_secs(2));
    }
}
