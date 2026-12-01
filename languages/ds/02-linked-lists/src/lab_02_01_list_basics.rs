//! Lab 02-01 — Singly linked list basics
//!
//! **Why this matters:** Lists train pointer discipline: who owns the tail, what happens on `take()`,
//! and how to reverse without allocating. Those patterns recur in trees, queues, and custom allocators.
//!
//! **Worked example:** `[1,2,3]` reversed by rewiring `next` while walking: prev=None,
//! head becomes `3→2→1→None`.
//!
//! **Complexity:** All operations `O(n)` in list length, `O(1)` extra space (reverse in-place).
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

#[derive(Debug, PartialEq, Eq)]
pub struct ListNode {
    pub val: i32,
    pub next: Option<Box<ListNode>>,
}

impl ListNode {
    pub fn new(val: i32) -> Self {
        Self { val, next: None }
    }
}

/// Build list from slice (head = first element).
pub fn from_slice(xs: &[i32]) -> Option<Box<ListNode>> {
    let mut head: Option<Box<ListNode>> = None;
    // Build by prepending then reverse, or walk tail — tail-walk is O(n^2), so accumulate rev.
    for &val in xs.iter().rev() {
        let mut node = Box::new(ListNode::new(val));
        node.next = head;
        head = Some(node);
    }
    head
}

/// Collect values head→tail.
pub fn to_vec(head: &Option<Box<ListNode>>) -> Vec<i32> {
    let mut out = Vec::new();
    let mut cur = head.as_ref();
    while let Some(node) = cur {
        out.push(node.val);
        cur = node.next.as_ref();
    }
    out
}

/// Reverse list; return new head.
pub fn reverse_list(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    let mut prev = None;
    let mut cur = head;
    while let Some(mut node) = cur {
        // Take ownership of the rest, then hand prev to `next`.
        cur = node.next.take();
        node.next = prev;
        prev = Some(node);
    }
    prev
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_and_reverse() {
        let h = from_slice(&[1, 2, 3, 4]);
        assert_eq!(to_vec(&h), vec![1, 2, 3, 4]);
        let r = reverse_list(h);
        assert_eq!(to_vec(&r), vec![4, 3, 2, 1]);
        assert_eq!(to_vec(&from_slice(&[])), Vec::<i32>::new());
    }
}