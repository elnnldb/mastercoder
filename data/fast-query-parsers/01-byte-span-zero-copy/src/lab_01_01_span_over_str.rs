//! Lab 01-01 — Span over &str
//!
//! **WHY:** Indices beat owned String copies for query slices.
//! **WORKED EXAMPLE:** Span resolves to substring without allocation.
//! **HARD MODE:** Wipe; rebuild Span::resolve + validate.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

impl Span {
    pub fn len(self) -> usize {
        self.end.saturating_sub(self.start)
    }

    pub fn resolve<'a>(self, src: &'a str) -> Option<&'a str> {
        if self.start > self.end || self.end > src.len() {
            return None;
        }
        if !src.is_char_boundary(self.start) || !src.is_char_boundary(self.end) {
            return None;
        }
        Some(&src[self.start..self.end])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_zero_copy() {
        let src = "SELECT id";
        let sp = Span { start: 7, end: 9 };
        let s = sp.resolve(src).unwrap();
        assert_eq!(s, "id");
        assert_eq!(s.as_ptr(), src[7..].as_ptr());
    }

    #[test]
    fn rejects_oob() {
        let src = "ab";
        assert!(Span { start: 0, end: 3 }.resolve(src).is_none());
        assert!(Span { start: 2, end: 1 }.resolve(src).is_none());
    }
}
