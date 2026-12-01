//! Lab 08-04 — Atomics
//!
//! # Learn the hard way
//!
//! `Ordering` is not optional trivia. `Relaxed` is fine for counters that
//! do not synchronize other data. When in doubt for shared flags that
//! publish data: `SeqCst` or `Acquire`/`Release` pairs.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;

pub fn concurrent_increment(threads: usize, per_thread: usize) -> usize {
    let counter = Arc::new(AtomicUsize::new(0));
    let mut handles = vec![];
    for _ in 0..threads {
        let c = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..per_thread {
                c.fetch_add(1, Ordering::Relaxed);
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    counter.load(Ordering::Relaxed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts() {
        assert_eq!(concurrent_increment(4, 1000), 4000);
    }
}
