//! Lab 03-02 — Parent-chain world solve
//!
//! **WHY:** Hierarchy: world = parent_world * local.
//! **WORKED EXAMPLE:** Walk parents and multiply.
//! **HARD MODE:** Wipe; rebuild chain solve.

use crate::lab_03_01_local_world::{local_matrix, mul3, transform_point, Mat3, Transform2D};

#[derive(Debug, Clone)]
pub struct Node {
    pub local: Transform2D,
    pub parent: Option<usize>,
}

pub fn world_matrix(nodes: &[Node], index: usize) -> Mat3 {
    let mut chain = Vec::new();
    let mut cur = Some(index);
    let mut guard = 0;
    while let Some(i) = cur {
        chain.push(i);
        cur = nodes[i].parent;
        guard += 1;
        assert!(guard <= nodes.len(), "cycle in parent chain");
    }
    chain.reverse();
    let mut world = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for i in chain {
        world = mul3(world, local_matrix(&nodes[i].local));
    }
    world
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn child_inherits_parent_translation() {
        let nodes = vec![
            Node {
                local: Transform2D {
                    tx: 10.0,
                    ty: 0.0,
                    rotation_rad: 0.0,
                    sx: 1.0,
                    sy: 1.0,
                },
                parent: None,
            },
            Node {
                local: Transform2D {
                    tx: 5.0,
                    ty: 2.0,
                    rotation_rad: 0.0,
                    sx: 1.0,
                    sy: 1.0,
                },
                parent: Some(0),
            },
        ];
        let w = world_matrix(&nodes, 1);
        let (x, y) = transform_point(w, 0.0, 0.0);
        assert!((x - 15.0).abs() < 1e-5 && (y - 2.0).abs() < 1e-5);
    }
}
