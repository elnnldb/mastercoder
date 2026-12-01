//! Lab 08-02 — Mutex & RwLock
//!
//! # Learn the hard way
//!
//! `Mutex` serializes all access. `RwLock` allows many readers XOR one writer.
//! Hold locks briefly. Never lock then await (async) — deadlock city.

use std::sync::{Arc, Mutex, RwLock};
use std::thread;

pub fn parallel_sum(xs: Vec<i64>, workers: usize) -> i64 {
    let workers = workers.max(1);
    let sum = Arc::new(Mutex::new(0_i64));
    let chunk = (xs.len() + workers - 1) / workers;
    let xs = Arc::new(xs);
    let mut handles = vec![];
    for i in 0..workers {
        let xs = Arc::clone(&xs);
        let sum = Arc::clone(&sum);
        handles.push(thread::spawn(move || {
            let start = i * chunk;
            if start >= xs.len() {
                return;
            }
            let end = (start + chunk).min(xs.len());
            let partial: i64 = xs[start..end].iter().sum();
            *sum.lock().unwrap() += partial;
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    // Temporary mutex guard must bind before deref (edition 2024 temporary scope).
    let total = *sum.lock().unwrap();
    total
}

pub fn rwlock_publish(readers: usize, final_value: i64) -> i64 {
    let slot = Arc::new(RwLock::new(0_i64));
    let mut handles = vec![];
    for _ in 0..readers {
        let s = Arc::clone(&slot);
        handles.push(thread::spawn(move || {
            let v = *s.read().unwrap();
            assert!(v >= 0);
        }));
    }
    {
        let s = Arc::clone(&slot);
        handles.push(thread::spawn(move || {
            *s.write().unwrap() = final_value;
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    let v = *slot.read().unwrap();
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums() {
        let xs: Vec<i64> = (1..=100).collect();
        assert_eq!(parallel_sum(xs.clone(), 4), xs.iter().sum());
    }

    #[test]
    fn rwlock_readers_writer() {
        assert_eq!(rwlock_publish(8, 42), 42);
    }
}
