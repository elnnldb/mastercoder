//! Lab 15-01 — Bump arena alloc
//!
//! **WHY:** AST nodes allocate cheaply in a bump arena.
//! **WORKED EXAMPLE:** Arena of strings with index handles.
//! **HARD MODE:** Wipe; rebuild BumpArena.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StrId(pub usize);

#[derive(Debug, Default)]
pub struct BumpArena {
    strings: Vec<String>,
}

impl BumpArena {
    pub fn alloc_str(&mut self, s: impl Into<String>) -> StrId {
        let id = StrId(self.strings.len());
        self.strings.push(s.into());
        id
    }

    pub fn get(&self, id: StrId) -> Option<&str> {
        self.strings.get(id.0).map(String::as_str)
    }

    pub fn len(&self) -> usize {
        self.strings.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alloc_and_get() {
        let mut a = BumpArena::default();
        let x = a.alloc_str("SELECT");
        let y = a.alloc_str("FROM");
        assert_eq!(a.get(x), Some("SELECT"));
        assert_eq!(a.get(y), Some("FROM"));
        assert_eq!(a.len(), 2);
    }
}
