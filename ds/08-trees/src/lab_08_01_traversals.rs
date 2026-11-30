//! Lab 08-01 — Binary tree traversals
//!
//! **Why this matters:** Traversal order defines how trees serialize to arrays, validate BSTs,
//! and feed DP on subtrees. Level-order with gaps models real leetcode-style inputs.
//!
//! **Worked example:** Tree `[1,2,3,null,null,4]` → inorder `[2,1,4,3]`, level-order `[[1],[2,3],[4]]`.
//!
//! **Complexity:** Each walk `O(n)` time, `O(h)` stack (h = height).
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

use std::collections::VecDeque;

#[derive(Debug, PartialEq, Eq)]
pub struct TreeNode {
    pub val: i32,
    pub left: Option<Box<TreeNode>>,
    pub right: Option<Box<TreeNode>>,
}

impl TreeNode {
    pub fn new(val: i32) -> Self {
        Self {
            val,
            left: None,
            right: None,
        }
    }
}

pub fn inorder(root: &Option<Box<TreeNode>>) -> Vec<i32> {
    let mut out = Vec::new();
    fn walk(node: &Option<Box<TreeNode>>, out: &mut Vec<i32>) {
        if let Some(n) = node {
            walk(&n.left, out);
            out.push(n.val);
            walk(&n.right, out);
        }
    }
    walk(root, &mut out);
    out
}

pub fn preorder(root: &Option<Box<TreeNode>>) -> Vec<i32> {
    let mut out = Vec::new();
    fn walk(node: &Option<Box<TreeNode>>, out: &mut Vec<i32>) {
        if let Some(n) = node {
            out.push(n.val);
            walk(&n.left, out);
            walk(&n.right, out);
        }
    }
    walk(root, &mut out);
    out
}

pub fn level_order(root: &Option<Box<TreeNode>>) -> Vec<Vec<i32>> {
    let mut levels = Vec::new();
    let mut q = VecDeque::new();
    if let Some(r) = root {
        q.push_back(r);
    }
    while !q.is_empty() {
        let width = q.len();
        let mut row = Vec::with_capacity(width);
        for _ in 0..width {
            let node = q.pop_front().unwrap();
            row.push(node.val);
            if let Some(ref l) = node.left {
                q.push_back(l);
            }
            if let Some(ref r) = node.right {
                q.push_back(r);
            }
        }
        levels.push(row);
    }
    levels
}

/// Helper: tree from level-order with None gaps as in BFS serialization.
pub fn from_level(vals: &[Option<i32>]) -> Option<Box<TreeNode>> {
    if vals.is_empty() || vals[0].is_none() {
        return None;
    }
    let mut root = Box::new(TreeNode::new(vals[0].unwrap()));
    // BFS queue of raw pointers — each serialized slot supplies left then right child.
    let mut queue: VecDeque<*mut TreeNode> = VecDeque::new();
    queue.push_back(std::ptr::from_mut(root.as_mut()));
    let mut idx = 1usize;
    while !queue.is_empty() && idx < vals.len() {
        let node = queue.pop_front().unwrap();
        // SAFETY: pointers come only from `Box`/`Option<Box>` slots we own; queue drains each once.
        unsafe {
            if idx < vals.len() {
                if let Some(v) = vals[idx] {
                    (*node).left = Some(Box::new(TreeNode::new(v)));
                    queue.push_back(std::ptr::from_mut(
                        (*node).left.as_mut().unwrap().as_mut(),
                    ));
                }
                idx += 1;
            }
            if idx < vals.len() {
                if let Some(v) = vals[idx] {
                    (*node).right = Some(Box::new(TreeNode::new(v)));
                    queue.push_back(std::ptr::from_mut(
                        (*node).right.as_mut().unwrap().as_mut(),
                    ));
                }
                idx += 1;
            }
        }
    }
    Some(root)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walks() {
        //   1
        //  / \
        // 2   3
        //    /
        //   4
        let root = from_level(&[
            Some(1),
            Some(2),
            Some(3),
            None,
            None,
            Some(4),
            None,
        ]);
        assert_eq!(inorder(&root), vec![2, 1, 4, 3]);
        assert_eq!(preorder(&root), vec![1, 2, 3, 4]);
        assert_eq!(level_order(&root), vec![vec![1], vec![2, 3], vec![4]]);
    }
}