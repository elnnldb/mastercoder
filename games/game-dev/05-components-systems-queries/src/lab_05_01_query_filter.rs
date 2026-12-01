//! Lab 05-01 — Query filter
//!
//! **WHY:** Systems iterate entities that match a component mask.
//! **WORKED EXAMPLE:** Bitmask query over entities.
//! **HARD MODE:** Wipe; rebuild filter.

pub const COMP_POS: u8 = 1 << 0;
pub const COMP_VEL: u8 = 1 << 1;
pub const COMP_HEALTH: u8 = 1 << 2;

#[derive(Debug, Clone, Copy)]
pub struct EntityMeta {
    pub id: u32,
    pub mask: u8,
}

pub fn query(entities: &[EntityMeta], required: u8) -> Vec<u32> {
    entities
        .iter()
        .filter(|e| e.mask & required == required)
        .map(|e| e.id)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_pos_vel() {
        let ents = [
            EntityMeta {
                id: 1,
                mask: COMP_POS | COMP_VEL,
            },
            EntityMeta {
                id: 2,
                mask: COMP_POS,
            },
            EntityMeta {
                id: 3,
                mask: COMP_POS | COMP_VEL | COMP_HEALTH,
            },
        ];
        assert_eq!(query(&ents, COMP_POS | COMP_VEL), vec![1, 3]);
    }
}
