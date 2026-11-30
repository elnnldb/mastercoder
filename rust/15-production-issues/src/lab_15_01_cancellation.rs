//! Lab 15-01 — Cancellation without leaks
//!
//! # Learn the hard way
//!
//! Cancel is a flag/signal, not always an alert-worthy error. Always join
//! (or abort) so threads/tasks do not leak under load.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

pub struct Job {
    cancel: Arc<AtomicBool>,
    handle: Option<thread::JoinHandle<()>>,
}

impl Job {
    pub fn spawn<F>(f: F) -> Self
    where
        F: FnOnce(Arc<AtomicBool>) + Send + 'static,
    {
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&cancel);
        let handle = thread::spawn(move || f(flag));
        Job {
            cancel,
            handle: Some(handle),
        }
    }

    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::SeqCst);
    }

    pub fn join(mut self) {
        if let Some(h) = self.handle.take() {
            h.join().expect("worker panicked");
        }
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancel.load(Ordering::SeqCst)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancel_stops() {
        let job = Job::spawn(|flag| {
            while !flag.load(Ordering::SeqCst) {
                thread::sleep(Duration::from_millis(5));
            }
        });
        job.cancel();
        assert!(job.is_cancelled());
        let start = Instant::now();
        job.join();
        assert!(start.elapsed() < Duration::from_secs(2));
    }
}
