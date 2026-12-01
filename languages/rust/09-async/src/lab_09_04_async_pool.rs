//! Lab 09-04 — Concurrency-limited worker pool
//!
//! # Learn the hard way
//!
//! Unbounded spawn is a production incident. Cap concurrency. Preserve
//! result order with indexed slots — completion order ≠ input order.

use std::sync::{mpsc, Arc, Mutex};
use std::thread;

pub fn pool_map<T, R, F>(jobs: Vec<T>, limit: usize, f: F) -> Vec<R>
where
    T: Send + 'static,
    R: Send + 'static,
    F: Fn(T) -> R + Send + Sync + 'static,
{
    let limit = limit.max(1);
    let n = jobs.len();
    if n == 0 {
        return Vec::new();
    }
    let f = Arc::new(f);
    let (tx, rx) = mpsc::channel::<(usize, R)>();
    // Semaphore: bounded sync_channel of permits. Receiver is NOT Clone —
    // wrap in Mutex so workers can share it (hard-way lesson).
    let (permit_tx, permit_rx) = mpsc::sync_channel::<()>(limit);
    for _ in 0..limit {
        permit_tx.send(()).unwrap();
    }
    let permit_rx = Arc::new(Mutex::new(permit_rx));

    let mut handles = vec![];
    for (i, job) in jobs.into_iter().enumerate() {
        let permit_rx = Arc::clone(&permit_rx);
        let permit_tx = permit_tx.clone();
        let tx = tx.clone();
        let f = Arc::clone(&f);
        handles.push(thread::spawn(move || {
            let _permit = permit_rx.lock().unwrap().recv().unwrap();
            let out = f(job);
            tx.send((i, out)).unwrap();
            // Return permit so another job can run.
            permit_tx.send(()).unwrap();
        }));
    }
    drop(tx);
    drop(permit_tx);

    let mut slots: Vec<Option<R>> = (0..n).map(|_| None).collect();
    for (i, r) in rx {
        slots[i] = Some(r);
    }
    for h in handles {
        h.join().unwrap();
    }
    slots.into_iter().map(|o| o.expect("missing result")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_order() {
        let out = pool_map(vec![1, 2, 3, 4], 2, |x| x * 10);
        assert_eq!(out, vec![10, 20, 30, 40]);
    }

    #[test]
    fn limit_zero_means_one() {
        let out = pool_map(vec![1, 2], 0, |x| x + 1);
        assert_eq!(out, vec![2, 3]);
    }
}
