//! Lab 08-02 — BST validate & insert
//!
//! **Why this matters:** BST invariants power O(h) search/insert; validating with open bounds
//! catches local-only checks that miss global violations.
//!
//! **Worked example:** Insert 3,4,5,7 into empty → standard BST inorder `3,4,5,7`.
//!
//! **Complexity:** Validate/insert `O(h)`; skewed tree degrades to `O(n)`.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

use crate::lab_08_01_traversals::TreeNode;

pub fn is_valid_bst(root: &Option<Box<TreeNode>>) -> bool {
    fn dfs(node: &Option<Box<TreeNode>>, lo: i64, hi: i64) -> bool {
        match node {
            None => true,
            Some(n) => {
                let v = n.val as i64;
                if v <= lo || v >= hi {
                    return false;
                }
                dfs(&n.left, lo, v) && dfs(&n.right, v, hi)
            }
        }
    }
    dfs(root, i64::MIN, i64::MAX)
}

pub fn insert_bst(root: Option<Box<TreeNode>>, val: i32) -> Option<Box<TreeNode>> {
    match root {
        None => Some(Box::new(TreeNode::new(val))),
        Some(mut node) => {
            if val < node.val {
                node.left = insert_bst(node.left.take(), val);
            } else if val > node.val {
                node.right = insert_bst(node.right.take(), val);
            }
            Some(node)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_08_01_traversals::{from_level, inorder};

    #[test]
    fn validate_and_insert() {
        let good = from_level(&[Some(2), Some(1), Some(3)]);
        assert!(is_valid_bst(&good));
        // 2 with left 3 is invalid
        let bad2 = Some(Box::new(TreeNode {
            val: 2,
            left: Some(Box::new(TreeNode::new(3))),
            right: Some(Box::new(TreeNode::new(1))),
        }));
        assert!(!is_valid_bst(&bad2));
        let mut t = None;
        for v in [5, 3, 7, 4] {
            t = insert_bst(t, v);
        }
        assert_eq!(inorder(&t), vec![3, 4, 5, 7]);
    }
}