//! Lab 08-03 — Channels
//!
//! # Learn the hard way
//!
//! Prefer message passing when ownership of work items can move.
//! Closing the sender ends the iterator on the receiver.

use std::sync::mpsc;
use std::thread;

pub fn produce_n(n: i32) -> Vec<i32> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        for i in 1..=n {
            tx.send(i).unwrap();
        }
    });
    rx.iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn produces() {
        let mut v = produce_n(5);
        v.sort();
        assert_eq!(v, vec![1, 2, 3, 4, 5]);
    }
}
