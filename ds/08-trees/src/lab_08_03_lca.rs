//! Lab 08-03 — LCA in binary tree (not assuming BST)
//!
//! **Why this matters:** Lowest common ancestor is the hinge for tree path queries, ancestry,
//! and many graph-to-tree reductions.
//!
//! **Worked example:** In the classic 3-5-1-6-2 tree, LCA(5,1)=3 and LCA(5,4)=5 because 5 is ancestor of 4.
//!
//! **Complexity:** `O(n)` one pass; recursion depth `O(h)`.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

use crate::lab_08_01_traversals::TreeNode;

/// Lowest common ancestor of nodes with values p and q (values unique).
pub fn lowest_common_ancestor(
    root: &Option<Box<TreeNode>>,
    p: i32,
    q: i32,
) -> Option<i32> {
    fn lca(node: &Option<Box<TreeNode>>, p: i32, q: i32) -> Option<i32> {
        let n = node.as_ref()?;
        if n.val == p || n.val == q {
            return Some(n.val);
        }
        let left = lca(&n.left, p, q);
        let right = lca(&n.right, p, q);
        match (left, right) {
            (Some(_), Some(_)) => Some(n.val),
            (Some(x), None) | (None, Some(x)) => Some(x),
            _ => None,
        }
    }
    lca(root, p, q)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_08_01_traversals::from_level;

    #[test]
    fn lca() {
        //        3
        //       / \
        //      5   1
        //     / \ / \
        //    6  2 0  8
        //      / \
        //     7   4
        let root = from_level(&[
            Some(3),
            Some(5),
            Some(1),
            Some(6),
            Some(2),
            Some(0),
            Some(8),
            None,
            None,
            Some(7),
            Some(4),
        ]);
        assert_eq!(lowest_common_ancestor(&root, 5, 1), Some(3));
        assert_eq!(lowest_common_ancestor(&root, 5, 4), Some(5));
    }
}