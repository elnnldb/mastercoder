//! Lab 02-03 — Merge sorted lists
//!
//! **Why this matters:** Merge is the backbone of merge sort and many multi-stream algorithms
//! (merge k lists, external sort). One dummy-head trick avoids special-casing empty lists.
//!
//! **Worked example:** `1→3→5` + `2→4→6` → compare heads, append smaller, advance that pointer → `1→2→3→4→5→6`.
//!
//! **Complexity:** `O(n + m)` time, `O(1)` extra space (only rewires pointers).
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

use crate::lab_02_01_list_basics::ListNode;

/// Merge two sorted lists into one sorted list.
pub fn merge_two(
    mut l1: Option<Box<ListNode>>,
    mut l2: Option<Box<ListNode>>,
) -> Option<Box<ListNode>> {
    let mut dummy = ListNode::new(0);
    let mut tail = &mut dummy;

    while l1.is_some() && l2.is_some() {
        let take_l1 = l1.as_ref().unwrap().val <= l2.as_ref().unwrap().val;
        if take_l1 {
            let mut node = l1.take().unwrap();
            l1 = node.next.take();
            tail.next = Some(node);
        } else {
            let mut node = l2.take().unwrap();
            l2 = node.next.take();
            tail.next = Some(node);
        }
        tail = tail.next.as_mut().unwrap();
    }
    tail.next = l1.or(l2);
    dummy.next
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_02_01_list_basics::{from_slice, to_vec};

    #[test]
    fn merge() {
        let a = from_slice(&[1, 3, 5]);
        let b = from_slice(&[2, 4, 6]);
        assert_eq!(to_vec(&merge_two(a, b)), vec![1, 2, 3, 4, 5, 6]);
        assert_eq!(to_vec(&merge_two(from_slice(&[]), from_slice(&[1]))), vec![1]);
    }
}