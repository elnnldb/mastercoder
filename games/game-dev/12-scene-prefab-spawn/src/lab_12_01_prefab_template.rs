//! Lab 12-01 — Prefab template
//!
//! **WHY:** Prefabs are data templates for entity graphs.
//! **WORKED EXAMPLE:** Prefab with named component blobs.
//! **HARD MODE:** Wipe; rebuild template struct.

#[derive(Debug, Clone, PartialEq)]
pub struct PrefabComponent {
    pub name: String,
    pub payload: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct Prefab {
    pub name: String,
    pub components: Vec<PrefabComponent>,
}

pub fn prefab_has(p: &Prefab, component: &str) -> bool {
    p.components.iter().any(|c| c.name == component)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn template_lists_components() {
        let p = Prefab {
            name: "Enemy".into(),
            components: vec![
                PrefabComponent {
                    name: "Transform".into(),
                    payload: vec![0, 0, 0, 0],
                },
                PrefabComponent {
                    name: "Health".into(),
                    payload: 100u32.to_le_bytes().to_vec(),
                },
            ],
        };
        assert!(prefab_has(&p, "Health"));
        assert!(!prefab_has(&p, "RigidBody"));
    }
}
