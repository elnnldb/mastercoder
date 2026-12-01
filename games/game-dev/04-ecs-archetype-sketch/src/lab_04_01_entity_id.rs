//! Lab 04-01 — Entity id allocator
//!
//! **WHY:** ECS needs stable (generation-aware) entity ids.
//! **WORKED EXAMPLE:** Allocate / free with generation bump.
//! **HARD MODE:** Wipe; rebuild allocator.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Entity {
    pub index: u32,
    pub generation: u32,
}

#[derive(Debug, Default)]
pub struct EntityAllocator {
    generations: Vec<u32>,
    free: Vec<u32>,
}

impl EntityAllocator {
    pub fn spawn(&mut self) -> Entity {
        if let Some(index) = self.free.pop() {
            let generation = self.generations[index as usize];
            Entity { index, generation }
        } else {
            let index = self.generations.len() as u32;
            self.generations.push(0);
            Entity {
                index,
                generation: 0,
            }
        }
    }

    pub fn despawn(&mut self, e: Entity) -> bool {
        let i = e.index as usize;
        if i >= self.generations.len() || self.generations[i] != e.generation {
            return false;
        }
        self.generations[i] = self.generations[i].wrapping_add(1);
        self.free.push(e.index);
        true
    }

    pub fn alive(&self, e: Entity) -> bool {
        let i = e.index as usize;
        i < self.generations.len() && self.generations[i] == e.generation
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recycle_bumps_generation() {
        let mut a = EntityAllocator::default();
        let e0 = a.spawn();
        assert!(a.despawn(e0));
        let e1 = a.spawn();
        assert_eq!(e1.index, e0.index);
        assert_eq!(e1.generation, e0.generation + 1);
        assert!(!a.alive(e0));
        assert!(a.alive(e1));
    }
}
