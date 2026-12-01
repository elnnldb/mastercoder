//! Lab 01-04 — 'static vs owned
//!
//! **WHY:** `'static` means the data can live for the rest of the program — literals, or leaked heap. It does **not** mean "on the heap forever." Hard mistake: demanding `'static` on API inputs to silence the compiler, then forcing callers to `Box::leak`. Prefer `String` / `Arc<str>` when you
//!
//! **WORKED EXAMPLE:** See lab 01-04: `needs_static("hi"), 2` must hold when you run `cargo test`.
//!
//! **HARD MODE:** After green, delete bodies, re-implement blind in 48h.
pub fn needs_static(s: &'static str) -> usize {
    s.len()
}

/// Own a copy so the caller can drop the source.
pub fn store_owned(s: &str) -> String {
    s.to_owned()
}

pub fn static_greeting() -> &'static str {
    "hello, rustmaster"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn static_ok() {
        assert_eq!(needs_static("hi"), 2);
        assert_eq!(static_greeting().len() > 0, true);
    }

    #[test]
    fn owned_from_temp() {
        let t = String::from("temp");
        let o = store_owned(&t);
        drop(t);
        assert_eq!(o, "temp");
    }
}
