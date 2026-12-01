//! Lab 12-02 — Spawn from prefab
//!
//! **WHY:** Spawning clones template into live entity ids.
//! **WORKED EXAMPLE:** Spawn N instances with unique ids.
//! **HARD MODE:** Wipe; rebuild spawner.

use crate::lab_12_01_prefab_template::Prefab;

#[derive(Debug, Clone, PartialEq)]
pub struct SpawnedEntity {
    pub id: u32,
    pub prefab: String,
    pub components: Vec<String>,
}

#[derive(Debug, Default)]
pub struct World {
    next_id: u32,
    pub entities: Vec<SpawnedEntity>,
}

impl World {
    pub fn spawn(&mut self, prefab: &Prefab) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        self.entities.push(SpawnedEntity {
            id,
            prefab: prefab.name.clone(),
            components: prefab.components.iter().map(|c| c.name.clone()).collect(),
        });
        id
    }

    pub fn spawn_n(&mut self, prefab: &Prefab, n: usize) -> Vec<u32> {
        (0..n).map(|_| self.spawn(prefab)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_12_01_prefab_template::PrefabComponent;

    #[test]
    fn spawns_unique_ids() {
        let p = Prefab {
            name: "Coin".into(),
            components: vec![PrefabComponent {
                name: "Sprite".into(),
                payload: vec![],
            }],
        };
        let mut w = World::default();
        let ids = w.spawn_n(&p, 3);
        assert_eq!(ids, vec![0, 1, 2]);
        assert_eq!(w.entities[1].prefab, "Coin");
        assert_eq!(w.entities[1].components, vec!["Sprite".to_string()]);
    }
}
