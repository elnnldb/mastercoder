//! Lab 00-04 — String / str slices
//!
//! **WHY:** - `String` = owned growable UTF-8 heap buffer. - `&str` = fat pointer `(ptr, len)` into UTF-8 bytes — **not** char count. - Indexing by byte can panic mid-codepoint (`"привет"[0..1]`). Iterate `chars()` / `char_indices()` for Unicode scalar safety.
//!
//! **WORKED EXAMPLE:** See lab 00-04: `first_n_chars("привет", 2), "пр"` must hold when you run `cargo test`.
//!
//! **HARD MODE:** After green, delete bodies, re-implement blind in 48h.
/// Return first `n` chars (Unicode scalars), not bytes.
pub fn first_n_chars(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

/// Split on first `:`; Err if missing.
pub fn split_once_colon(s: &str) -> Result<(&str, &str), &'static str> {
    // `split_once` returns borrows into `s` — no allocation.
    s.split_once(':').ok_or("missing ':'")
}

/// Trim ASCII whitespace and lowercase (owned).
pub fn normalize(s: &str) -> String {
    s.trim().to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chars_not_bytes() {
        assert_eq!(first_n_chars("привет", 2), "пр");
    }

    #[test]
    fn split_ok_err() {
        assert_eq!(split_once_colon("a:b:c").unwrap(), ("a", "b:c"));
        assert!(split_once_colon("abc").is_err());
    }

    #[test]
    fn normalize_ws() {
        assert_eq!(normalize("  Hi There  "), "hi there");
    }
}
