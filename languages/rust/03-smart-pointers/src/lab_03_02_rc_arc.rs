//! Lab 03-02 — Rc / Arc
//!
//! **WHY:** `Rc` = single-thread shared ownership (refcount). Not `Send`. `Arc` = atomic refcount — cross-thread. Cloning is cheap (bump count); cloning the *inner* `String` is not.
//!
//! **WORKED EXAMPLE:** See lab 03-02: `a.as_str(), exp` must hold when you run `cargo test`.
//!
//! **HARD MODE:** After green, delete bodies, re-implement blind in 48h.
use std::rc::Rc;
use std::sync::Arc;
use std::thread;

pub fn share_three(s: String) -> (Rc<String>, Rc<String>, Rc<String>) {
    let a = Rc::new(s);
    let b = Rc::clone(&a);
    let c = Rc::clone(&a);
    (a, b, c)
}

pub fn strong_count_of(r: &Rc<String>) -> usize {
    Rc::strong_count(r)
}

pub fn arc_across_threads(s: String) -> String {
    let arc = Arc::new(s);
    let expected = arc.as_str().to_string();
    let mut handles = vec![];
    for _ in 0..2 {
        let a = Arc::clone(&arc);
        let exp = expected.clone();
        handles.push(thread::spawn(move || {
            assert_eq!(a.as_str(), exp);
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    expected
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rc_share() {
        let (a, b, c) = share_three("x".into());
        assert_eq!(strong_count_of(&a), 3);
        assert!(Rc::ptr_eq(&a, &b) && Rc::ptr_eq(&b, &c));
        drop(c);
        assert_eq!(strong_count_of(&a), 2);
    }

    #[test]
    fn arc_threads() {
        assert_eq!(arc_across_threads("shared".into()), "shared");
    }
}
