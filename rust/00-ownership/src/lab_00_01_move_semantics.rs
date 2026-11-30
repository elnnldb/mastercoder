//! Lab 00-01 — Move semantics & partial moves
//!
//! **WHY:** Mental model: ownership is linear. When you pass `p: Person` into a function, the caller's `p` is **gone** — the compiler forbids use-after-move. Partial moves peel off one field; the rest stays in a struct you must rebuild or patch.
//!
//! **WORKED EXAMPLE:** See lab 00-01: `into_parts(p), ("Ada".into(), 36)` must hold when you run `cargo test`.
//!
//! **HARD MODE:** After green, delete bodies, re-implement blind in 48h.
#[derive(Debug, PartialEq)]
pub struct Person {
    pub name: String,
    pub age: u32,
}

/// Take ownership of `p` and return `(name, age)`.
pub fn into_parts(p: Person) -> (String, u32) {
    // Field destructuring moves `name` and copies `age` (u32: Copy).
    // After this, `p` is fully moved — no drop of `p` as a whole; fields are taken.
    (p.name, p.age)
}

/// Move only `name` out; return `(name, Person { name: String::new(), age })`.
/// Hint: use `std::mem::take` or reconstruct.
pub fn take_name(mut p: Person) -> (String, Person) {
    // `mem::take` replaces `name` with the type's default (empty String) while
    // moving the real buffer out. Common mistake: `let name = p.name` then using
    // `p` — only works if you don't need a valid `p` afterward; here we return `p`.
    let name = std::mem::take(&mut p.name);
    (name, p)
}

/// Swap two owned values without `std::mem::swap` (use a temp).
pub fn swap_strings(a: &mut String, b: &mut String) {
    // `&mut` is a *loan*, not a move of the whole String — we exchange heap buffers
    // in place. Forgetting a temp leaves aliasing bugs; swap without temp teaches
    // that assignment moves out of the right-hand side.
    let tmp = std::mem::take(a);
    *a = std::mem::take(b);
    *b = tmp;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn into_parts_moves() {
        let p = Person { name: "Ada".into(), age: 36 };
        assert_eq!(into_parts(p), ("Ada".into(), 36));
    }

    #[test]
    fn take_name_partial() {
        let p = Person { name: "Grace".into(), age: 40 };
        let (name, rest) = take_name(p);
        assert_eq!(name, "Grace");
        assert_eq!(rest.age, 40);
        assert!(rest.name.is_empty());
    }

    #[test]
    fn swap_works() {
        let mut a = String::from("a");
        let mut b = String::from("b");
        swap_strings(&mut a, &mut b);
        assert_eq!((a.as_str(), b.as_str()), ("b", "a"));
    }
}