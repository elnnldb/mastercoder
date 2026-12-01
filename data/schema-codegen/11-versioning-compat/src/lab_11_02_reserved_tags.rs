//! Lab 11-02 — Reserved tags for future fields
//!
//! **WHY:** TLV schemas reserve tag numbers so later versions can mint fields without reuse.
//! **WORKED EXAMPLE:** used {0,1}, reserved {2,3}; allocate next → 2.
//! **HARD MODE:** Rebuild allocator; never hand out reserved-for-deletion tags.

use std::collections::BTreeSet;

#[derive(Debug, Default)]
pub struct TagSpace {
    used: BTreeSet<u32>,
    reserved: BTreeSet<u32>,
}

impl TagSpace {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn mark_used(&mut self, tag: u32) -> Result<(), String> {
        if self.reserved.contains(&tag) {
            return Err(format!("tag {tag} is reserved"));
        }
        self.used.insert(tag);
        Ok(())
    }
    pub fn reserve(&mut self, tag: u32) -> Result<(), String> {
        if self.used.contains(&tag) {
            return Err(format!("tag {tag} already used"));
        }
        self.reserved.insert(tag);
        Ok(())
    }
    pub fn allocate_next(&mut self) -> u32 {
        let mut t = 0u32;
        loop {
            if !self.used.contains(&t) && !self.reserved.contains(&t) {
                self.used.insert(t);
                return t;
            }
            t += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reserve_and_alloc() {
        let mut ts = TagSpace::new();
        ts.mark_used(0).unwrap();
        ts.mark_used(1).unwrap();
        ts.reserve(2).unwrap();
        assert_eq!(ts.allocate_next(), 3);
        assert!(ts.mark_used(2).is_err());
    }
}
