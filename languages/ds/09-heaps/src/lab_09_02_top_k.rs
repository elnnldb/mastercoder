//! Lab 09-02 — Top K frequent elements
//!
//! **Why this matters:** Frequency + size-k heap selects dominant items without sorting all keys —
//! standard for logs, streams, and "hot keys" dashboards.
//!
//! **Worked example:** `[1,1,1,2,2,3]`, k=2 → counts {1:3,2:2,3:1} → top `[1,2]`.
//!
//! **Complexity:** `O(n + m log k)` with m unique keys; `O(k)` heap space.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

/// k most frequent numbers; any order OK among ties — tests sort.
pub fn top_k_frequent(nums: &[i32], k: usize) -> Vec<i32> {
    let mut freq = HashMap::new();
    for &x in nums {
        *freq.entry(x).or_insert(0usize) += 1;
    }
    // Max-heap stores Reverse(freq) so we evict the least frequent when len > k.
    let mut heap = BinaryHeap::new();
    for (&key, &count) in &freq {
        heap.push(Reverse((count, key)));
        if heap.len() > k {
            heap.pop();
        }
    }
    heap.into_iter().map(|Reverse((_, key))| key).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn topk() {
        let mut got = top_k_frequent(&[1, 1, 1, 2, 2, 3], 2);
        got.sort();
        assert_eq!(got, vec![1, 2]);
    }
}