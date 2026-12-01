//! Lab 09-02 — Default for missing field
//!
//! **WHY:** Older writers omit new fields; readers supply defaults.
//! **WORKED EXAMPLE:** missing `name` → "".
//! **HARD MODE:** Rebuild defaults table.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct User { pub id: u64, pub name: String, pub active: bool }

impl Default for User {
    fn default() -> Self { Self { id: 0, name: String::new(), active: true } }
}

pub fn merge_partial(base: User, id: Option<u64>, name: Option<String>, active: Option<bool>) -> User {
    User {
        id: id.unwrap_or(base.id),
        name: name.unwrap_or(base.name),
        active: active.unwrap_or(base.active),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults() {
        let u = merge_partial(User::default(), Some(3), None, None);
        assert_eq!(u.id, 3);
        assert_eq!(u.name, "");
        assert!(u.active);
    }
}
