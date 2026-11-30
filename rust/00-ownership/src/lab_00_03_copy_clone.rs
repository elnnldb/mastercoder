//! Lab 00-03 — Copy vs Clone
//!
//! **WHY:** - **`Copy`**: bitwise duplicate on assign. Only for types with no ownership / destructor semantics (`i32`, pure stacks of Copy fields). Implementing `Drop` forbids `Copy`. - **`Clone`**: explicit, may allocate (`String`, `Vec`). Always available
//!
//! **WORKED EXAMPLE:** See lab 00-03: `!std::ptr::eq(a.text.as_ptr(), b.text.as_ptr()) || a.text.is_empty()` must hold when you run `cargo test`.
//!
//! **HARD MODE:** After green, delete bodies, re-implement blind in 48h.
/// `i32` fields are `Copy`, so `Point` can be `Copy` too.
#[derive(Debug, PartialEq, Copy, Clone)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, PartialEq)]
pub struct Label {
    pub text: String,
}

impl Clone for Label {
    fn clone(&self) -> Self {
        // Deep copy the heap buffer — new allocation, independent drop.
        Label {
            text: self.text.clone(),
        }
    }
}

/// Duplicate a Copy value via assignment — return `(p, p)`.
///
/// Because `Point: Copy`, `p` is still usable after the first use in the tuple.
pub fn dup_point(p: Point) -> (Point, Point) {
    (p, p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn point_is_copy() {
        fn assert_copy<T: Copy>(_t: T) {}
        assert_copy(Point { x: 1, y: 2 });
        let (a, b) = dup_point(Point { x: 1, y: 2 });
        assert_eq!(a, b);
    }

    #[test]
    fn label_clone_deep() {
        let a = Label { text: "hi".into() };
        let b = a.clone();
        assert_eq!(a, b);
        assert!(!std::ptr::eq(a.text.as_ptr(), b.text.as_ptr()) || a.text.is_empty());
    }
}
