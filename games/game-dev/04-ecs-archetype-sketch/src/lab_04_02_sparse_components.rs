//! Lab 04-02 — Sparse component store
//!
//! **WHY:** Sketch of sparse set / map: entity → component.
//! **WORKED EXAMPLE:** Insert/get/remove Position by entity index.
//! **HARD MODE:** Wipe; rebuild store.

use crate::lab_04_01_entity_id::Entity;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Default)]
pub struct SparsePositions {
    map: HashMap<u32, (u32, Position)>,
}

impl SparsePositions {
    pub fn insert(&mut self, e: Entity, p: Position) {
        self.map.insert(e.index, (e.generation, p));
    }

    pub fn get(&self, e: Entity) -> Option<&Position> {
        match self.map.get(&e.index) {
            Some((gen, p)) if *gen == e.generation => Some(p),
            _ => None,
        }
    }

    pub fn remove(&mut self, e: Entity) -> Option<Position> {
        match self.map.remove(&e.index) {
            Some((gen, p)) if gen == e.generation => Some(p),
            Some(other) => {
                self.map.insert(e.index, other);
                None
            }
            None => None,
        }
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_04_01_entity_id::EntityAllocator;

    #[test]
    fn insert_get_remove() {
        let mut alloc = EntityAllocator::default();
        let e = alloc.spawn();
        let mut store = SparsePositions::default();
        store.insert(e, Position { x: 1.0, y: 2.0 });
        assert_eq!(store.get(e), Some(&Position { x: 1.0, y: 2.0 }));
        assert_eq!(store.remove(e), Some(Position { x: 1.0, y: 2.0 }));
        assert!(store.get(e).is_none());
    }

    #[test]
    fn stale_entity_misses() {
        let mut alloc = EntityAllocator::default();
        let e = alloc.spawn();
        let mut store = SparsePositions::default();
        store.insert(e, Position { x: 0.0, y: 0.0 });
        alloc.despawn(e);
        let recycled = alloc.spawn();
        // Recycled id reuses index with bumped generation; old handle must miss.
        store.insert(recycled, Position { x: 9.0, y: 9.0 });
        assert!(store.get(e).is_none());
        assert_eq!(store.get(recycled), Some(&Position { x: 9.0, y: 9.0 }));
    }
}
