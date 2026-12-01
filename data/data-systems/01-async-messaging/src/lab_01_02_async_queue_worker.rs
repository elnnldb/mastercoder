//! Lab 01-02 — In-process async queue worker
//!
//! **WHY:** Producers and consumers meet at a queue — the skeleton of every messaging system.
//! **WORKED EXAMPLE:** push 3 jobs; worker drains them in order.
//! **HARD MODE:** Wipe; add graceful cancel drain; teach why unbounded queues hide backpressure.

use std::collections::VecDeque;

pub fn run_worker<T: Clone, F: FnMut(&T)>(jobs: &[T], mut handler: F) -> Vec<T> {
    let mut q: VecDeque<Option<T>> = VecDeque::new();
    let mut processed = Vec::new();
    for job in jobs {
        q.push_back(Some(job.clone()));
    }
    q.push_back(None);
    while let Some(item) = q.pop_front() {
        match item {
            None => break,
            Some(job) => {
                handler(&job);
                processed.push(job);
            }
        }
    }
    processed
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn worker_order() {
        let mut seen = Vec::new();
        let out = run_worker(&[1, 2, 3], |x| seen.push(*x));
        assert_eq!(out, vec![1, 2, 3]);
        assert_eq!(seen, vec![1, 2, 3]);
    }
}
