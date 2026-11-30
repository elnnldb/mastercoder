#!/usr/bin/env python3
"""One-shot scaffold for dsmaster (idempotent for missing files only)."""
from __future__ import annotations

import os
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

MODULES: list[dict] = [
    {
        "dir": "00-complexity",
        "pkg": "ds_00_complexity",
        "title": "Complexity & Rust DSA Floor",
        "outcome": "Big-O, amortized analysis, ownership costs of common structures",
        "lesson": """# 00 — Complexity & Rust DSA Floor

If you cannot state time/space bounds and *why*, you do not own the algorithm. Rust makes costs explicit via ownership and allocation.

## Mental model

```
Problem → Model (ADTs) → Algorithm → Complexity proof → Rust implementation
```

## 1. Asymptotic notation

- Big-O = upper bound (worst-case unless said otherwise)
- Θ = tight; Ω = lower bound
- Drop constants and lower-order terms: `3n² + 100n` → `O(n²)`
- Compare families: `O(1) < O(log n) < O(n) < O(n log n) < O(n²) < O(2ⁿ)`

## 2. Amortized analysis

- Array `push` is amortized `O(1)` despite occasional `O(n)` realloc
- Accounting / potential methods justify “cheap on average”
- Rust `Vec`: capacity doubling; `reserve` vs grow-on-demand

## 3. Ownership & DS cost

| Structure | Contiguous? | Cache | Typical ops |
|-----------|-------------|-------|-------------|
| `Vec<T>` | yes | excellent | random access `O(1)`, push amortized `O(1)` |
| `VecDeque` | ring | good | ends `O(1)` |
| `LinkedList` | no | poor | splice `O(1)` if you have cursor; usually avoid |
| `HashMap` | buckets | ok | expected `O(1)` |
| `BTreeMap` | nodes | ok | `O(log n)` ordered |

**Expert habit:** prefer contiguous memory unless topology demands pointers.

## 4. Recurrence cheat sheet

- Master theorem intuition for divide-and-conquer
- `T(n) = T(n/2) + O(1)` → `O(log n)`
- `T(n) = 2T(n/2) + O(n)` → `O(n log n)`

## Lab protocol

Implement `todo!()` bodies. Tests define the contract. Do not change tests unless wrong.

```bash
cargo lab 00-01
```

## Checkpoint questions

1. Why is `Vec` push amortized O(1), not worst-case O(1)?
2. When is `LinkedList` the right choice in Rust?
3. What does “expected O(1)” for HashMap assume?
""",
        "labs": [
            (
                "00_01_big_o",
                "00-01",
                '''//! Lab 00-01 — Big-O classification helpers
//!
//! Return the "dominant" complexity class as a short tag used by tests.

/// Classify a loop that visits each of n elements once.
pub fn classify_linear_scan() -> &'static str {
    todo!("return \\"O(n)\\"")
}

/// Nested i in 0..n, j in 0..n → ?
pub fn classify_nested_n_n() -> &'static str {
    todo!("return \\"O(n^2)\\"")
}

/// Binary search on sorted slice length n.
pub fn classify_binary_search() -> &'static str {
    todo!("return \\"O(log n)\\"")
}

/// Merge sort style: T(n)=2T(n/2)+O(n).
pub fn classify_mergesort() -> &'static str {
    todo!("return \\"O(n log n)\\"")
}

/// Given ops counts for input sizes, guess the best-fitting class among
/// ["O(1)", "O(log n)", "O(n)", "O(n log n)", "O(n^2)"].
/// `samples` is pairs of (n, ops). Prefer the tightest that upper-bounds growth.
pub fn guess_class(samples: &[(u64, u64)]) -> &'static str {
    let _ = samples;
    todo!("guess_class")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_classes() {
        assert_eq!(classify_linear_scan(), "O(n)");
        assert_eq!(classify_nested_n_n(), "O(n^2)");
        assert_eq!(classify_binary_search(), "O(log n)");
        assert_eq!(classify_mergesort(), "O(n log n)");
    }

    #[test]
    fn guess_from_samples() {
        // roughly n
        let linear = &[(10, 10), (100, 100), (1000, 1000)];
        assert_eq!(guess_class(linear), "O(n)");
        // roughly n^2
        let quad = &[(10, 100), (20, 400), (40, 1600)];
        assert_eq!(guess_class(quad), "O(n^2)");
    }
}
''',
            ),
            (
                "00_02_amortized",
                "00-02",
                '''//! Lab 00-02 — Amortized Vec growth accounting

/// Simulate Vec capacity doubling starting at cap=0.
/// For `pushes` appends, return (final_len, final_cap, total_copies)
/// where total_copies counts element moves during reallocs
/// (each reallocation of size c copies c elements).
pub fn simulate_doubling_growth(pushes: usize) -> (usize, usize, usize) {
    let _ = pushes;
    todo!("simulate_doubling_growth")
}

/// True if average copies per push for `n` pushes is < 2.0
/// (classic doubling amortized bound is < 2).
pub fn amortized_copies_under_two(n: usize) -> bool {
    let _ = n;
    todo!("amortized_copies_under_two")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn growth_path() {
        // 0→1→2→4→8 for 5 pushes: copies 0+1+2+4 = 7
        assert_eq!(simulate_doubling_growth(5), (5, 8, 7));
        assert_eq!(simulate_doubling_growth(1), (1, 1, 0));
        assert_eq!(simulate_doubling_growth(0), (0, 0, 0));
    }

    #[test]
    fn amortized_bound() {
        assert!(amortized_copies_under_two(1024));
        assert!(amortized_copies_under_two(1));
    }
}
''',
            ),
            (
                "00_03_ownership_cost",
                "00-03",
                '''//! Lab 00-03 — Choose the right structure (by operation)

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Structure {
    Vec,
    VecDeque,
    LinkedList,
    HashMap,
    BTreeMap,
}

/// Pick the best default structure for the described workload.
pub fn pick_structure(workload: &str) -> Structure {
    let _ = workload;
    todo!("pick_structure")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks() {
        assert_eq!(pick_structure("random_index_access"), Structure::Vec);
        assert_eq!(pick_structure("push_pop_both_ends"), Structure::VecDeque);
        assert_eq!(pick_structure("expected_o1_keyed_lookup"), Structure::HashMap);
        assert_eq!(pick_structure("ordered_keys_range_scan"), Structure::BTreeMap);
        assert_eq!(pick_structure("splice_in_middle_with_cursor"), Structure::LinkedList);
    }
}
''',
            ),
        ],
    },
    {
        "dir": "01-arrays-strings",
        "pkg": "ds_01_arrays_strings",
        "title": "Arrays & Strings",
        "outcome": "Two pointers, sliding window, prefix sums — cache-friendly core",
        "lesson": """# 01 — Arrays & Strings

Contiguous memory is the default weapon. Most interview/contest “array” problems are pointer games on a `Vec`/`&[T]`.

## Patterns

1. **Two pointers** — sorted pair sum, partition, reverse in-place
2. **Sliding window** — longest/shortest subarray with constraint
3. **Prefix sums** — range sum in O(1) after O(n) preprocess
4. **In-place partition** — Dutch national flag / move zeros

## Rust notes

- Prefer `&[T]` / `&mut [T]` over owning when possible
- `windows`, `chunks`, iterators — but know manual indices for algorithms
- Beware integer overflow in prefix sums (`i64` accumulators)

## Checkpoint

1. When does sliding window fail (negative numbers)?
2. Prefix sum for range [l, r] inclusive formula?
""",
        "labs": [
            (
                "01_01_two_pointers",
                "01-01",
                '''//! Lab 01-01 — Two pointers

/// Indices i < j such that nums[i] + nums[j] == target. nums is sorted ascending.
pub fn two_sum_sorted(nums: &[i32], target: i32) -> Option<(usize, usize)> {
    let _ = (nums, target);
    todo!("two_sum_sorted")
}

/// Reverse the slice in place.
pub fn reverse_in_place<T>(xs: &mut [T]) {
    let _ = xs;
    todo!("reverse_in_place")
}

/// Move all zeros to the end, preserving relative order of non-zeros. In-place.
pub fn move_zeros(nums: &mut [i32]) {
    let _ = nums;
    todo!("move_zeros")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_sum() {
        assert_eq!(two_sum_sorted(&[1, 2, 3, 4, 6], 10), Some((3, 4)));
        assert_eq!(two_sum_sorted(&[1, 2, 3], 100), None);
    }

    #[test]
    fn reverse_and_zeros() {
        let mut v = vec![1, 2, 3, 4];
        reverse_in_place(&mut v);
        assert_eq!(v, vec![4, 3, 2, 1]);
        let mut z = vec![0, 1, 0, 3, 12];
        move_zeros(&mut z);
        assert_eq!(z, vec![1, 3, 12, 0, 0]);
    }
}
''',
            ),
            (
                "01_02_sliding_window",
                "01-02",
                '''//! Lab 01-02 — Sliding window

/// Length of longest substring without repeating characters.
pub fn length_of_longest_substring(s: &str) -> usize {
    let _ = s;
    todo!("length_of_longest_substring")
}

/// Minimum length of a contiguous subarray of which the sum is >= target.
/// Return 0 if impossible. nums are positive.
pub fn min_subarray_len(target: i32, nums: &[i32]) -> usize {
    let _ = (target, nums);
    todo!("min_subarray_len")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn longest_unique() {
        assert_eq!(length_of_longest_substring("abcabcbb"), 3);
        assert_eq!(length_of_longest_substring("bbbbb"), 1);
        assert_eq!(length_of_longest_substring("pwwkew"), 3);
        assert_eq!(length_of_longest_substring(""), 0);
    }

    #[test]
    fn min_len() {
        assert_eq!(min_subarray_len(7, &[2, 3, 1, 2, 4, 3]), 2);
        assert_eq!(min_subarray_len(100, &[1, 2, 3]), 0);
    }
}
''',
            ),
            (
                "01_03_prefix_sums",
                "01-03",
                '''//! Lab 01-03 — Prefix sums

/// Build prefix where prefix[0]=0 and prefix[i+1] = sum(nums[0..=i]).
pub fn build_prefix(nums: &[i64]) -> Vec<i64> {
    let _ = nums;
    todo!("build_prefix")
}

/// Sum of nums[l..=r] using prefix (inclusive). Assume valid indices.
pub fn range_sum(prefix: &[i64], l: usize, r: usize) -> i64 {
    let _ = (prefix, l, r);
    todo!("range_sum")
}

/// Count number of subarrays that sum to `k` (any integers, including negatives).
pub fn subarray_sum_equals_k(nums: &[i32], k: i32) -> i32 {
    let _ = (nums, k);
    todo!("subarray_sum_equals_k")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefix_range() {
        let p = build_prefix(&[1, 2, 3, 4]);
        assert_eq!(p, vec![0, 1, 3, 6, 10]);
        assert_eq!(range_sum(&p, 1, 3), 9);
        assert_eq!(range_sum(&p, 0, 0), 1);
    }

    #[test]
    fn equals_k() {
        assert_eq!(subarray_sum_equals_k(&[1, 1, 1], 2), 2);
        assert_eq!(subarray_sum_equals_k(&[1, 2, 3], 3), 2);
    }
}
''',
            ),
        ],
    },
    {
        "dir": "02-linked-lists",
        "pkg": "ds_02_linked_lists",
        "title": "Linked Lists",
        "outcome": "Pointer rewiring: reverse, cycle, merge — Box/Option idioms",
        "lesson": """# 02 — Linked Lists

In Rust, singly linked lists teach `Option<Box<Node>>` ownership. Prefer `Vec` in production unless you need O(1) splice with a cursor.

## Classics

- Reverse iterative & recursive
- Detect cycle (Floyd)
- Merge two sorted lists
- Find middle (slow/fast)
- Remove nth from end

## Rust traps

- Cannot have two `&mut` to neighbors easily — redesign or use indices/`unsafe`/arena
- `take()` on `Option` is your friend for rewiring
""",
        "labs": [
            (
                "02_01_list_basics",
                "02-01",
                '''//! Lab 02-01 — Singly linked list basics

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
    let _ = xs;
    todo!("from_slice")
}

/// Collect values head→tail.
pub fn to_vec(head: &Option<Box<ListNode>>) -> Vec<i32> {
    let _ = head;
    todo!("to_vec")
}

/// Reverse list; return new head.
pub fn reverse_list(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    let _ = head;
    todo!("reverse_list")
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
''',
            ),
            (
                "02_02_cycle_middle",
                "02-02",
                '''//! Lab 02-02 — Cycle detection & middle (index-based ring for cycle tests)
//!
//! For cycle detection without Rc, use a Vec-backed graph of next indices.
//! `next[i]` is the successor of node i, or None if terminal.

/// Floyd: true if following `next` from 0 eventually cycles.
pub fn has_cycle(next: &[Option<usize>]) -> bool {
    let _ = next;
    todo!("has_cycle")
}

/// Return middle value of singly-linked values (lower mid if even length).
/// Implemented on a slice for simplicity: middle of `xs`.
pub fn middle_value(xs: &[i32]) -> Option<i32> {
    let _ = xs;
    todo!("middle_value")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cycles() {
        // 0→1→2→1
        assert!(has_cycle(&[Some(1), Some(2), Some(1)]));
        // 0→1→2→None
        assert!(!has_cycle(&[Some(1), Some(2), None]));
        assert!(!has_cycle(&[]));
    }

    #[test]
    fn middle() {
        assert_eq!(middle_value(&[1, 2, 3, 4, 5]), Some(3));
        assert_eq!(middle_value(&[1, 2, 3, 4]), Some(2));
        assert_eq!(middle_value(&[]), None);
    }
}
''',
            ),
            (
                "02_03_merge",
                "02-03",
                '''//! Lab 02-03 — Merge sorted lists

use crate::lab_02_01_list_basics::{from_slice, to_vec, ListNode};

/// Merge two sorted lists into one sorted list.
pub fn merge_two(
    l1: Option<Box<ListNode>>,
    l2: Option<Box<ListNode>>,
) -> Option<Box<ListNode>> {
    let _ = (l1, l2);
    todo!("merge_two")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merge() {
        let a = from_slice(&[1, 3, 5]);
        let b = from_slice(&[2, 4, 6]);
        assert_eq!(to_vec(&merge_two(a, b)), vec![1, 2, 3, 4, 5, 6]);
        assert_eq!(to_vec(&merge_two(from_slice(&[]), from_slice(&[1]))), vec![1]);
    }
}
''',
            ),
        ],
    },
    {
        "dir": "03-stacks-queues",
        "pkg": "ds_03_stacks_queues",
        "title": "Stacks & Queues",
        "outcome": "Monotonic stack, min-stack, ring buffer deque",
        "lesson": """# 03 — Stacks & Queues

LIFO / FIFO + monotonic tricks unlock next-greater, histogram, sliding window maximum.

## Must-know

- Min stack: O(1) getMin with aux stack
- Monotonic increasing/decreasing stack
- Circular buffer / `VecDeque`
- Queue via two stacks

## Checkpoint

When do you pop from a monotonic decreasing stack while scanning left→right?
""",
        "labs": [
            (
                "03_01_min_stack",
                "03-01",
                '''//! Lab 03-01 — Min stack

#[derive(Default)]
pub struct MinStack {
    // TODO: fields
}

impl MinStack {
    pub fn new() -> Self {
        todo!("MinStack::new")
    }

    pub fn push(&mut self, val: i32) {
        let _ = val;
        todo!("push")
    }

    pub fn pop(&mut self) {
        todo!("pop")
    }

    pub fn top(&self) -> i32 {
        todo!("top")
    }

    pub fn get_min(&self) -> i32 {
        todo!("get_min")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn min_ops() {
        let mut s = MinStack::new();
        s.push(-2);
        s.push(0);
        s.push(-3);
        assert_eq!(s.get_min(), -3);
        s.pop();
        assert_eq!(s.top(), 0);
        assert_eq!(s.get_min(), -2);
    }
}
''',
            ),
            (
                "03_02_monotonic",
                "03-02",
                '''//! Lab 03-02 — Next greater element

/// For each nums[i], next greater element to the right, or -1.
pub fn next_greater(nums: &[i32]) -> Vec<i32> {
    let _ = nums;
    todo!("next_greater")
}

/// Daily temperatures: days until a warmer day; 0 if none. Same length as `t`.
pub fn daily_temperatures(t: &[i32]) -> Vec<i32> {
    let _ = t;
    todo!("daily_temperatures")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greater() {
        assert_eq!(next_greater(&[2, 1, 2, 4, 3]), vec![4, 2, 4, -1, -1]);
    }

    #[test]
    fn temps() {
        assert_eq!(
            daily_temperatures(&[73, 74, 75, 71, 69, 72, 76, 73]),
            vec![1, 1, 4, 2, 1, 1, 0, 0]
        );
    }
}
''',
            ),
            (
                "03_03_ring_buffer",
                "03-03",
                '''//! Lab 03-03 — Fixed-capacity ring buffer queue

pub struct RingBuffer<T> {
    // TODO
    _marker: std::marker::PhantomData<T>,
}

impl<T> RingBuffer<T> {
    pub fn with_capacity(cap: usize) -> Self {
        let _ = cap;
        todo!("with_capacity")
    }

    pub fn len(&self) -> usize {
        todo!("len")
    }

    pub fn is_empty(&self) -> bool {
        todo!("is_empty")
    }

    /// false if full
    pub fn push_back(&mut self, val: T) -> bool {
        let _ = val;
        todo!("push_back")
    }

    pub fn pop_front(&mut self) -> Option<T> {
        todo!("pop_front")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ring() {
        let mut q = RingBuffer::with_capacity(2);
        assert!(q.push_back(1));
        assert!(q.push_back(2));
        assert!(!q.push_back(3));
        assert_eq!(q.pop_front(), Some(1));
        assert!(q.push_back(3));
        assert_eq!(q.pop_front(), Some(2));
        assert_eq!(q.pop_front(), Some(3));
        assert_eq!(q.pop_front(), None);
    }
}
''',
            ),
        ],
    },
    {
        "dir": "04-hashing",
        "pkg": "ds_04_hashing",
        "title": "Hashing",
        "outcome": "HashMap/HashSet patterns, frequency maps, rolling hash intro",
        "lesson": """# 04 — Hashing

Expected O(1) lookup changes algorithm design. Know collision reality and when to use `BTreeMap`.

## Patterns

- Frequency counting
- Two-sum / complement map
- Group anagrams (sorted key or letter counts)
- Rolling hash (Rabin–Karp) for substring search

## Rust

- `HashMap`/`HashSet` from `std::collections`
- Custom `Hash` + `Eq` for keys
- SipHash is DoS-resistant; FxHash for trusted inputs in hot paths
""",
        "labs": [
            (
                "04_01_two_sum",
                "04-01",
                '''//! Lab 04-01 — Hash map two-sum (unsorted)

/// Return 0-based indices i < j with nums[i]+nums[j]==target.
pub fn two_sum(nums: &[i32], target: i32) -> Option<(usize, usize)> {
    let _ = (nums, target);
    todo!("two_sum")
}

/// First recurring character in s, if any.
pub fn first_recurring(s: &str) -> Option<char> {
    let _ = s;
    todo!("first_recurring")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_sum_hash() {
        assert_eq!(two_sum(&[3, 2, 4], 6), Some((1, 2)));
        assert_eq!(two_sum(&[1, 2, 3], 7), None);
    }

    #[test]
    fn recurring() {
        assert_eq!(first_recurring("acbbac"), Some('b'));
        assert_eq!(first_recurring("abc"), None);
    }
}
''',
            ),
            (
                "04_02_anagrams",
                "04-02",
                '''//! Lab 04-02 — Group anagrams

/// Group strings that are anagrams; order of groups and within groups may vary —
/// tests will normalize.
pub fn group_anagrams(strs: &[String]) -> Vec<Vec<String>> {
    let _ = strs;
    todo!("group_anagrams")
}

pub fn is_anagram(a: &str, b: &str) -> bool {
    let _ = (a, b);
    todo!("is_anagram")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn normalize(mut groups: Vec<Vec<String>>) -> Vec<Vec<String>> {
        for g in &mut groups {
            g.sort();
        }
        groups.sort_by(|a, b| a[0].cmp(&b[0]));
        groups
    }

    #[test]
    fn anagrams() {
        assert!(is_anagram("listen", "silent"));
        assert!(!is_anagram("foo", "bar"));
        let input = ["eat", "tea", "tan", "ate", "nat", "bat"]
            .into_iter()
            .map(str::to_string)
            .collect::<Vec<_>>();
        let got = normalize(group_anagrams(&input));
        assert_eq!(got.len(), 3);
        assert!(got.iter().any(|g| g == &vec!["ate".into(), "eat".into(), "tea".into()]));
    }
}
''',
            ),
            (
                "04_03_rolling_hash",
                "04-03",
                '''//! Lab 04-03 — Rabin–Karp style rolling hash search

/// Return starting indices where `pattern` occurs in `text` (byte-oriented ASCII).
/// Empty pattern → empty vec. Use a rolling hash; verify matches to avoid collisions.
pub fn find_anagram_indices(text: &str, pattern: &str) -> Vec<usize> {
    let _ = (text, pattern);
    todo!("find_anagram_indices — substring search")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search() {
        assert_eq!(find_anagram_indices("aaaaa", "aa"), vec![0, 1, 2, 3]);
        assert_eq!(find_anagram_indices("hello", "ll"), vec![2]);
        assert_eq!(find_anagram_indices("hello", "world"), Vec::<usize>::new());
        assert_eq!(find_anagram_indices("abc", ""), Vec::<usize>::new());
    }
}
''',
            ),
        ],
    },
    {
        "dir": "05-recursion-backtracking",
        "pkg": "ds_05_recursion_backtracking",
        "title": "Recursion & Backtracking",
        "outcome": "State-space search: subsets, permutations, constraint pruning",
        "lesson": """# 05 — Recursion & Backtracking

Explore → choose → recurse → undo. Prune early. Watch stack depth.

## Templates

- Subsets / combinations
- Permutations
- N-Queens / sudoku-style constraints
- Maze pathfinding DFS

## Rust

- Prefer iterative when depth ≈ n large
- Clone carefully; undo mutations instead of cloning trees of state
""",
        "labs": [
            (
                "05_01_subsets",
                "05-01",
                '''//! Lab 05-01 — Subsets

/// All subsets of nums (unique elements). Order of subsets may vary; tests sort.
pub fn subsets(nums: &[i32]) -> Vec<Vec<i32>> {
    let _ = nums;
    todo!("subsets")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn norm(mut v: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        for s in &mut v {
            s.sort();
        }
        v.sort();
        v
    }

    #[test]
    fn all_subsets() {
        let got = norm(subsets(&[1, 2, 3]));
        assert_eq!(
            got,
            norm(vec![
                vec![],
                vec![1],
                vec![2],
                vec![3],
                vec![1, 2],
                vec![1, 3],
                vec![2, 3],
                vec![1, 2, 3],
            ])
        );
    }
}
''',
            ),
            (
                "05_02_permutations",
                "05-02",
                '''//! Lab 05-02 — Permutations

pub fn permute(nums: &[i32]) -> Vec<Vec<i32>> {
    let _ = nums;
    todo!("permute")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perms() {
        let mut got = permute(&[1, 2, 3]);
        got.sort();
        let mut expect = vec![
            vec![1, 2, 3],
            vec![1, 3, 2],
            vec![2, 1, 3],
            vec![2, 3, 1],
            vec![3, 1, 2],
            vec![3, 2, 1],
        ];
        expect.sort();
        assert_eq!(got, expect);
    }
}
''',
            ),
            (
                "05_03_n_queens",
                "05-03",
                '''//! Lab 05-03 — N-Queens count

/// Number of distinct solutions to place n queens on n×n board.
pub fn total_n_queens(n: i32) -> i32 {
    let _ = n;
    todo!("total_n_queens")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queens() {
        assert_eq!(total_n_queens(1), 1);
        assert_eq!(total_n_queens(4), 2);
        assert_eq!(total_n_queens(8), 92);
    }
}
''',
            ),
        ],
    },
    {
        "dir": "06-sorting",
        "pkg": "ds_06_sorting",
        "title": "Sorting",
        "outcome": "Implement merge/quick/heap sort; know stable vs unstable; counting sort",
        "lesson": """# 06 — Sorting

Sorting is a reduction target. Know invariants, stability, and lower bound `Ω(n log n)` for comparison sorts.

## Implement & compare

| Algo | Avg | Worst | Stable | Extra mem |
|------|-----|-------|--------|-----------|
| Merge | n log n | n log n | yes | O(n) |
| Quick | n log n | n² | no | O(log n) |
| Heap | n log n | n log n | no | O(1) |
| Counting | n+k | n+k | yes | O(k) |

Rust: `slice::sort` (stable) vs `sort_unstable`.
""",
        "labs": [
            (
                "06_01_mergesort",
                "06-01",
                '''//! Lab 06-01 — Mergesort

pub fn mergesort(nums: &mut [i32]) {
    let _ = nums;
    todo!("mergesort")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts() {
        let mut a = vec![5, 1, 4, 2, 8, 0];
        mergesort(&mut a);
        assert_eq!(a, vec![0, 1, 2, 4, 5, 8]);
        let mut b: Vec<i32> = vec![];
        mergesort(&mut b);
        assert!(b.is_empty());
    }
}
''',
            ),
            (
                "06_02_quicksort",
                "06-02",
                '''//! Lab 06-02 — Quicksort (Hoare or Lomuto)

pub fn quicksort(nums: &mut [i32]) {
    let _ = nums;
    todo!("quicksort")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts() {
        let mut a = vec![3, 6, 8, 10, 1, 2, 1];
        quicksort(&mut a);
        assert_eq!(a, vec![1, 1, 2, 3, 6, 8, 10]);
    }
}
''',
            ),
            (
                "06_03_counting_sort",
                "06-03",
                '''//! Lab 06-03 — Counting sort for non-negative integers ≤ max_val

pub fn counting_sort(nums: &[u32], max_val: u32) -> Vec<u32> {
    let _ = (nums, max_val);
    todo!("counting_sort")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts() {
        assert_eq!(
            counting_sort(&[4, 2, 2, 8, 3, 3, 1], 8),
            vec![1, 2, 2, 3, 3, 4, 8]
        );
    }
}
''',
            ),
        ],
    },
    {
        "dir": "07-binary-search",
        "pkg": "ds_07_binary_search",
        "title": "Binary Search",
        "outcome": "Lower/upper bound, search-on-answer, rotated array",
        "lesson": """# 07 — Binary Search

Binary search is about a **monotonic predicate**, not just “find in sorted array.”

## Templates

- Find exact
- Lower bound (first `>= x`)
- Upper bound (first `> x`)
- Maximize/minimize `mid` where `feasible(mid)`

Off-by-one is the boss fight. Write invariants in comments.
""",
        "labs": [
            (
                "07_01_bounds",
                "07-01",
                '''//! Lab 07-01 — Lower / upper bound on sorted ascending slice

/// First index i where a[i] >= x, or a.len() if none.
pub fn lower_bound(a: &[i32], x: i32) -> usize {
    let _ = (a, x);
    todo!("lower_bound")
}

/// First index i where a[i] > x, or a.len() if none.
pub fn upper_bound(a: &[i32], x: i32) -> usize {
    let _ = (a, x);
    todo!("upper_bound")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounds() {
        let a = [1, 2, 2, 2, 4, 5];
        assert_eq!(lower_bound(&a, 2), 1);
        assert_eq!(upper_bound(&a, 2), 4);
        assert_eq!(lower_bound(&a, 3), 4);
        assert_eq!(lower_bound(&a, 6), 6);
    }
}
''',
            ),
            (
                "07_02_search_answer",
                "07-02",
                '''//! Lab 07-02 — Binary search on answer: koko eating bananas

/// Min eating speed to finish `piles` in `h` hours (ceil division per pile).
pub fn min_eating_speed(piles: &[i32], h: i32) -> i32 {
    let _ = (piles, h);
    todo!("min_eating_speed")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn koko() {
        assert_eq!(min_eating_speed(&[3, 6, 7, 11], 8), 4);
        assert_eq!(min_eating_speed(&[30, 11, 23, 4, 20], 5), 30);
        assert_eq!(min_eating_speed(&[30, 11, 23, 4, 20], 6), 23);
    }
}
''',
            ),
            (
                "07_03_rotated",
                "07-03",
                '''//! Lab 07-03 — Search in rotated sorted array (distinct elements)

pub fn search_rotated(nums: &[i32], target: i32) -> Option<usize> {
    let _ = (nums, target);
    todo!("search_rotated")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotated() {
        assert_eq!(search_rotated(&[4, 5, 6, 7, 0, 1, 2], 0), Some(4));
        assert_eq!(search_rotated(&[4, 5, 6, 7, 0, 1, 2], 3), None);
        assert_eq!(search_rotated(&[1], 1), Some(0));
    }
}
''',
            ),
        ],
    },
    {
        "dir": "08-trees",
        "pkg": "ds_08_trees",
        "title": "Trees & BST",
        "outcome": "Traversals, BST invariants, LCA, serialize",
        "lesson": """# 08 — Trees & BST

Binary trees: recursive structure + stack/queue traversals. BST: inorder is sorted.

## Core

- Pre/in/post + level order
- Validate BST (bounds, not only local)
- Lowest common ancestor
- Height / balanced check
- Serialize / deserialize

Rust: `Option<Box<TreeNode>>` or arena `Vec` with indices for graphs of trees.
""",
        "labs": [
            (
                "08_01_traversals",
                "08-01",
                '''//! Lab 08-01 — Binary tree traversals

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
    let _ = root;
    todo!("inorder")
}

pub fn preorder(root: &Option<Box<TreeNode>>) -> Vec<i32> {
    let _ = root;
    todo!("preorder")
}

pub fn level_order(root: &Option<Box<TreeNode>>) -> Vec<Vec<i32>> {
    let _ = root;
    todo!("level_order")
}

/// Helper: tree from level-order with None gaps as i32::MIN sentinel in builder below.
pub fn from_level(vals: &[Option<i32>]) -> Option<Box<TreeNode>> {
    let _ = vals;
    todo!("from_level")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walks() {
        //   1
        //  / \\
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
''',
            ),
            (
                "08_02_bst",
                "08-02",
                '''//! Lab 08-02 — BST validate & insert

use crate::lab_08_01_traversals::{from_level, TreeNode};

pub fn is_valid_bst(root: &Option<Box<TreeNode>>) -> bool {
    let _ = root;
    todo!("is_valid_bst")
}

pub fn insert_bst(root: Option<Box<TreeNode>>, val: i32) -> Option<Box<TreeNode>> {
    let _ = (root, val);
    todo!("insert_bst")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_08_01_traversals::inorder;

    #[test]
    fn validate_and_insert() {
        let good = from_level(&[Some(2), Some(1), Some(3)]);
        assert!(is_valid_bst(&good));
        let bad = from_level(&[Some(2), Some(3), Some(1)]); // wrong placement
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
        let _ = bad;
    }
}
''',
            ),
            (
                "08_03_lca",
                "08-03",
                '''//! Lab 08-03 — LCA in binary tree (not assuming BST)

use crate::lab_08_01_traversals::{from_level, TreeNode};

/// Lowest common ancestor of nodes with values p and q (values unique).
pub fn lowest_common_ancestor(
    root: &Option<Box<TreeNode>>,
    p: i32,
    q: i32,
) -> Option<i32> {
    let _ = (root, p, q);
    todo!("lowest_common_ancestor")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lca() {
        //        3
        //       / \\
        //      5   1
        //     / \\ / \\
        //    6  2 0  8
        //      / \\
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
''',
            ),
        ],
    },
    {
        "dir": "09-heaps",
        "pkg": "ds_09_heaps",
        "title": "Heaps & Priority Queues",
        "outcome": "Binary heap ops, top-k, streaming median",
        "lesson": """# 09 — Heaps

Priority queue: extract-min/max in O(log n). Binary heap over `Vec`.

Rust: `BinaryHeap` is max-heap; use `Reverse` for min-heap.

## Patterns

- Top-k with size-k heap
- Merge k sorted lists
- Running median (two heaps)
""",
        "labs": [
            (
                "09_01_binary_heap",
                "09-01",
                '''//! Lab 09-01 — Binary min-heap from scratch (i32)

#[derive(Default)]
pub struct MinHeap {
    // TODO: data: Vec<i32>
}

impl MinHeap {
    pub fn new() -> Self {
        todo!("new")
    }

    pub fn len(&self) -> usize {
        todo!("len")
    }

    pub fn push(&mut self, val: i32) {
        let _ = val;
        todo!("push")
    }

    pub fn peek(&self) -> Option<i32> {
        todo!("peek")
    }

    pub fn pop(&mut self) -> Option<i32> {
        todo!("pop")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heap_order() {
        let mut h = MinHeap::new();
        for x in [5, 3, 8, 1, 4] {
            h.push(x);
        }
        assert_eq!(h.peek(), Some(1));
        let mut out = vec![];
        while let Some(x) = h.pop() {
            out.push(x);
        }
        assert_eq!(out, vec![1, 3, 4, 5, 8]);
    }
}
''',
            ),
            (
                "09_02_top_k",
                "09-02",
                '''//! Lab 09-02 — Top K frequent elements

/// k most frequent numbers; any order OK among ties — tests sort.
pub fn top_k_frequent(nums: &[i32], k: usize) -> Vec<i32> {
    let _ = (nums, k);
    todo!("top_k_frequent")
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
''',
            ),
            (
                "09_03_median",
                "09-03",
                '''//! Lab 09-03 — Running median

#[derive(Default)]
pub struct MedianFinder {
    // TODO: two heaps
}

impl MedianFinder {
    pub fn new() -> Self {
        todo!("new")
    }

    pub fn add_num(&mut self, num: i32) {
        let _ = num;
        todo!("add_num")
    }

    pub fn find_median(&self) -> f64 {
        todo!("find_median")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn median() {
        let mut m = MedianFinder::new();
        m.add_num(1);
        m.add_num(2);
        assert!((m.find_median() - 1.5).abs() < 1e-9);
        m.add_num(3);
        assert!((m.find_median() - 2.0).abs() < 1e-9);
    }
}
''',
            ),
        ],
    },
    {
        "dir": "10-graphs-bfs-dfs",
        "pkg": "ds_10_graphs_bfs_dfs",
        "title": "Graphs — BFS & DFS",
        "outcome": "Adj list, components, topo sort, bipartite, grid DFS",
        "lesson": """# 10 — Graphs BFS/DFS

Model first: directed? weighted? implicit grid?

## Toolkit

- Adj list `Vec<Vec<usize>>`
- BFS shortest unweighted path
- DFS components / cycle detect
- Kahn topological sort
- Bipartite coloring

Complexity: O(V+E) for both traversals.
""",
        "labs": [
            (
                "10_01_components",
                "10-01",
                '''//! Lab 10-01 — Connected components (undirected)

/// `n` nodes 0..n-1, undirected edges. Return component count.
pub fn count_components(n: usize, edges: &[(usize, usize)]) -> usize {
    let _ = (n, edges);
    todo!("count_components")
}

/// BFS distances from `src`; unreachable = -1.
pub fn bfs_distances(n: usize, edges: &[(usize, usize)], src: usize) -> Vec<i32> {
    let _ = (n, edges, src);
    todo!("bfs_distances")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comps_and_dist() {
        assert_eq!(count_components(5, &[(0, 1), (1, 2), (3, 4)]), 2);
        assert_eq!(
            bfs_distances(4, &[(0, 1), (1, 2), (3, 0)], 0),
            vec![0, 1, 2, 1]
        );
    }
}
''',
            ),
            (
                "10_02_topo",
                "10-02",
                '''//! Lab 10-02 — Topological sort (Kahn). Return None if cycle.

pub fn topo_sort(n: usize, edges: &[(usize, usize)]) -> Option<Vec<usize>> {
    let _ = (n, edges);
    todo!("topo_sort")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn topo() {
        let order = topo_sort(4, &[(0, 1), (0, 2), (1, 3), (2, 3)]).unwrap();
        let pos: Vec<_> = {
            let mut p = vec![0; 4];
            for (i, &v) in order.iter().enumerate() {
                p[v] = i;
            }
            p
        };
        assert!(pos[0] < pos[1] && pos[0] < pos[2] && pos[1] < pos[3] && pos[2] < pos[3]);
        assert!(topo_sort(2, &[(0, 1), (1, 0)]).is_none());
    }
}
''',
            ),
            (
                "10_03_bipartite",
                "10-03",
                '''//! Lab 10-03 — Is bipartite? (undirected)

pub fn is_bipartite(n: usize, edges: &[(usize, usize)]) -> bool {
    let _ = (n, edges);
    todo!("is_bipartite")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colorable() {
        assert!(is_bipartite(4, &[(0, 1), (1, 2), (2, 3), (3, 0)]));
        assert!(!is_bipartite(3, &[(0, 1), (1, 2), (2, 0)]));
    }
}
''',
            ),
        ],
    },
    {
        "dir": "11-shortest-paths-mst",
        "pkg": "ds_11_shortest_paths_mst",
        "title": "Shortest Paths & MST",
        "outcome": "Dijkstra, Bellman-Ford, Union-Find, Kruskal",
        "lesson": """# 11 — Shortest Paths & MST

| Algo | Weights | Neg cycles | Complexity |
|------|---------|------------|------------|
| BFS | uniform | n/a | O(V+E) |
| Dijkstra | non-neg | no | O((V+E) log V) |
| Bellman-Ford | any | detects | O(VE) |
| Kruskal+UF | MST | — | O(E log E) |

Union-Find: path compression + union by rank → almost O(1) per op.
""",
        "labs": [
            (
                "11_01_dijkstra",
                "11-01",
                '''//! Lab 11-01 — Dijkstra (non-negative weights)

/// edges: (u, v, w) directed. Return dist from src; unreachable = i64::MAX.
pub fn dijkstra(n: usize, edges: &[(usize, usize, i64)], src: usize) -> Vec<i64> {
    let _ = (n, edges, src);
    todo!("dijkstra")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortest() {
        let d = dijkstra(
            5,
            &[(0, 1, 10), (0, 2, 3), (2, 1, 1), (1, 3, 2), (2, 3, 8), (3, 4, 7)],
            0,
        );
        assert_eq!(d, vec![0, 4, 3, 6, 13]);
    }
}
''',
            ),
            (
                "11_02_bellman_ford",
                "11-02",
                '''//! Lab 11-02 — Bellman-Ford; Err if negative cycle reachable from src

pub fn bellman_ford(
    n: usize,
    edges: &[(usize, usize, i64)],
    src: usize,
) -> Result<Vec<i64>, ()> {
    let _ = (n, edges, src);
    todo!("bellman_ford")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bf() {
        let d = bellman_ford(3, &[(0, 1, 1), (1, 2, -1), (0, 2, 4)], 0).unwrap();
        assert_eq!(d[2], 0);
        assert!(bellman_ford(2, &[(0, 1, 1), (1, 0, -2)], 0).is_err());
    }
}
''',
            ),
            (
                "11_03_union_find_mst",
                "11-03",
                '''//! Lab 11-03 — Union-Find + Kruskal MST weight

pub struct UnionFind {
    // TODO
}

impl UnionFind {
    pub fn new(n: usize) -> Self {
        let _ = n;
        todo!("new")
    }

    pub fn find(&mut self, x: usize) -> usize {
        let _ = x;
        todo!("find")
    }

    /// Returns true if merged (were disconnected).
    pub fn union(&mut self, a: usize, b: usize) -> bool {
        let _ = (a, b);
        todo!("union")
    }
}

/// Undirected MST total weight; None if disconnected.
pub fn mst_weight(n: usize, edges: &[(usize, usize, i64)]) -> Option<i64> {
    let _ = (n, edges);
    todo!("mst_weight")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uf_mst() {
        let mut uf = UnionFind::new(3);
        assert!(uf.union(0, 1));
        assert!(!uf.union(0, 1));
        assert_eq!(uf.find(0), uf.find(1));
        assert_eq!(
            mst_weight(4, &[(0, 1, 1), (1, 2, 2), (0, 2, 3), (2, 3, 4)]),
            Some(7)
        );
        assert_eq!(mst_weight(3, &[(0, 1, 1)]), None);
    }
}
''',
            ),
        ],
    },
    {
        "dir": "12-dp-fundamentals",
        "pkg": "ds_12_dp_fundamentals",
        "title": "Dynamic Programming I",
        "outcome": "1D/2D DP: knapsack, LCS, LIS, grid paths",
        "lesson": """# 12 — Dynamic Programming I

DP = recursion + memo / tabulation on overlapping subproblems + optimal substructure.

## Ritual

1. Define state `dp[...]` meaning in one sentence
2. Transition
3. Base cases
4. Dimension order / rolling arrays
5. Reconstruct answer if needed

## Classics

Climbing stairs, house robber, 0/1 knapsack, coin change, LCS, LIS (n log n), unique paths.
""",
        "labs": [
            (
                "12_01_one_dim",
                "12-01",
                '''//! Lab 12-01 — 1D DP

pub fn climb_stairs(n: i32) -> i32 {
    let _ = n;
    todo!("climb_stairs")
}

/// Max sum of non-adjacent houses.
pub fn rob(nums: &[i32]) -> i32 {
    let _ = nums;
    todo!("rob")
}

/// Fewest coins to make amount; -1 if impossible. coins positive.
pub fn coin_change(coins: &[i32], amount: i32) -> i32 {
    let _ = (coins, amount);
    todo!("coin_change")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_d() {
        assert_eq!(climb_stairs(3), 3);
        assert_eq!(climb_stairs(5), 8);
        assert_eq!(rob(&[2, 7, 9, 3, 1]), 12);
        assert_eq!(coin_change(&[1, 2, 5], 11), 3);
        assert_eq!(coin_change(&[2], 3), -1);
    }
}
''',
            ),
            (
                "12_02_knapsack_lcs",
                "12-02",
                '''//! Lab 12-02 — Knapsack & LCS

/// 0/1 knapsack max value; weights/values same length; capacity W.
pub fn knapsack(weights: &[usize], values: &[i32], w: usize) -> i32 {
    let _ = (weights, values, w);
    todo!("knapsack")
}

pub fn lcs_len(a: &str, b: &str) -> usize {
    let _ = (a, b);
    todo!("lcs_len")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knap_lcs() {
        assert_eq!(knapsack(&[1, 2, 3], &[6, 10, 12], 5), 22);
        assert_eq!(lcs_len("abcde", "ace"), 3);
        assert_eq!(lcs_len("abc", "def"), 0);
    }
}
''',
            ),
            (
                "12_03_lis",
                "12-03",
                '''//! Lab 12-03 — LIS length in O(n log n)

pub fn lis_len(nums: &[i32]) -> usize {
    let _ = nums;
    todo!("lis_len")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lis() {
        assert_eq!(lis_len(&[10, 9, 2, 5, 3, 7, 101, 18]), 4);
        assert_eq!(lis_len(&[0, 1, 0, 3, 2, 3]), 4);
        assert_eq!(lis_len(&[]), 0);
    }
}
''',
            ),
        ],
    },
    {
        "dir": "13-dp-advanced",
        "pkg": "ds_13_dp_advanced",
        "title": "Dynamic Programming II",
        "outcome": "Interval DP, bitmask DP, digit DP — hardcore territory",
        "lesson": """# 13 — Dynamic Programming II

Hard mode: state includes subsets, intervals, or digit prefixes.

## Families

- **Interval DP**: burst balloons / matrix chain — enumerate split `k`
- **Bitmask DP**: TSP-style `dp[mask][i]`
- **Digit DP**: count numbers ≤ R with property; tight flag

Draw the state. If you cannot name it, you cannot code it.
""",
        "labs": [
            (
                "13_01_interval",
                "13-01",
                '''//! Lab 13-01 — Matrix chain multiplication min multiplications

/// dims length n+1 for n matrices: matrix i is dims[i] x dims[i+1]
pub fn matrix_chain(dims: &[usize]) -> usize {
    let _ = dims;
    todo!("matrix_chain")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mcm() {
        // (1x2)*(2x3)*(3x4) → either order: 1*2*3 + 1*3*4 = 18 or 2*3*4 + 1*2*4 = 32 → 18
        assert_eq!(matrix_chain(&[1, 2, 3, 4]), 18);
        assert_eq!(matrix_chain(&[10, 20, 30]), 6000);
    }
}
''',
            ),
            (
                "13_02_bitmask",
                "13-02",
                '''//! Lab 13-02 — Assignment / TSP mini: min cost assign jobs

/// cost[i][j] = cost of person i doing job j; n×n. Min total assignment cost.
pub fn min_assignment(cost: &[Vec<i32>]) -> i32 {
    let _ = cost;
    todo!("min_assignment")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assign() {
        let c = vec![vec![9, 2, 7], vec![6, 4, 3], vec![5, 8, 1]];
        assert_eq!(min_assignment(&c), 9); // 2+6+1 or equivalents
    }
}
''',
            ),
            (
                "13_03_digit_dp",
                "13-03",
                '''//! Lab 13-03 — Count integers in [0, n] whose digit sum equals target

pub fn count_digit_sum(n: i32, target: i32) -> i32 {
    let _ = (n, target);
    todo!("count_digit_sum")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digit_sum() {
        // 0..20 with digit sum 2: 2,11,20 → 3
        assert_eq!(count_digit_sum(20, 2), 3);
        assert_eq!(count_digit_sum(10, 1), 2); // 1,10
        assert_eq!(count_digit_sum(0, 0), 1);
    }
}
''',
            ),
        ],
    },
    {
        "dir": "14-greedy",
        "pkg": "ds_14_greedy",
        "title": "Greedy Algorithms",
        "outcome": "Exchange argument mindset: intervals, jumps, gas station",
        "lesson": """# 14 — Greedy

Greedy works when local choice extends to global optimum — prove with exchange / stay-ahead.

## Hits

- Interval scheduling (earliest finish)
- Jump game / jump II
- Gas station circuit
- Huffman (priority queue)

Counterexample instinct: if greedy fails a tiny case, stop.
""",
        "labs": [
            (
                "14_01_intervals",
                "14-01",
                '''//! Lab 14-01 — Max non-overlapping intervals

/// intervals as [start, end); return max count selectable without overlap.
pub fn max_non_overlapping(intervals: &[[i32; 2]]) -> usize {
    let _ = intervals;
    todo!("max_non_overlapping")
}

/// Min arrows to burst balloons (inclusive intervals [start,end]).
pub fn find_min_arrows(points: &[[i32; 2]]) -> i32 {
    let _ = points;
    todo!("find_min_arrows")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intervals() {
        assert_eq!(
            max_non_overlapping(&[[1, 2], [2, 3], [3, 4], [1, 3]]),
            3
        );
        assert_eq!(
            find_min_arrows(&[[10, 16], [2, 8], [1, 6], [7, 12]]),
            2
        );
    }
}
''',
            ),
            (
                "14_02_jump",
                "14-02",
                '''//! Lab 14-02 — Jump game

pub fn can_jump(nums: &[i32]) -> bool {
    let _ = nums;
    todo!("can_jump")
}

pub fn jump_min(nums: &[i32]) -> i32 {
    let _ = nums;
    todo!("jump_min")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jumps() {
        assert!(can_jump(&[2, 3, 1, 1, 4]));
        assert!(!can_jump(&[3, 2, 1, 0, 4]));
        assert_eq!(jump_min(&[2, 3, 1, 1, 4]), 2);
    }
}
''',
            ),
            (
                "14_03_gas_station",
                "14-03",
                '''//! Lab 14-03 — Gas station circuit start index or -1

pub fn can_complete_circuit(gas: &[i32], cost: &[i32]) -> i32 {
    let _ = (gas, cost);
    todo!("can_complete_circuit")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn circuit() {
        assert_eq!(
            can_complete_circuit(&[1, 2, 3, 4, 5], &[3, 4, 5, 1, 2]),
            3
        );
        assert_eq!(
            can_complete_circuit(&[2, 3, 4], &[3, 4, 3]),
            -1
        );
    }
}
''',
            ),
        ],
    },
    {
        "dir": "15-advanced-ds",
        "pkg": "ds_15_advanced_ds",
        "title": "Advanced Data Structures",
        "outcome": "Trie, Fenwick tree, Segment tree — contest power tools",
        "lesson": """# 15 — Advanced Data Structures

When arrays/hashmaps are not enough: prefix trees and range structures.

## Trie

Insert/search/prefix O(L). Autocomplete, word break helper.

## Fenwick (BIT)

Prefix sums with point updates: O(log n).

## Segment tree

Range query + point/range update; flexible merge (sum/min/gcd).

Build intuition with sum queries first.
""",
        "labs": [
            (
                "15_01_trie",
                "15-01",
                '''//! Lab 15-01 — Trie (ASCII lowercase)

#[derive(Default)]
pub struct Trie {
    // TODO
}

impl Trie {
    pub fn new() -> Self {
        todo!("new")
    }

    pub fn insert(&mut self, word: &str) {
        let _ = word;
        todo!("insert")
    }

    pub fn search(&self, word: &str) -> bool {
        let _ = word;
        todo!("search")
    }

    pub fn starts_with(&self, prefix: &str) -> bool {
        let _ = prefix;
        todo!("starts_with")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trie() {
        let mut t = Trie::new();
        t.insert("apple");
        assert!(t.search("apple"));
        assert!(!t.search("app"));
        assert!(t.starts_with("app"));
        t.insert("app");
        assert!(t.search("app"));
    }
}
''',
            ),
            (
                "15_02_fenwick",
                "15-02",
                '''//! Lab 15-02 — Fenwick tree (1-indexed internally OK)

pub struct Fenwick {
    // TODO
}

impl Fenwick {
    pub fn new(n: usize) -> Self {
        let _ = n;
        todo!("new")
    }

    /// Add `delta` at 0-based index i.
    pub fn add(&mut self, i: usize, delta: i64) {
        let _ = (i, delta);
        todo!("add")
    }

    /// Prefix sum of [0..=i] inclusive; i may be 0-based. If empty, define sum_to(-1)=0 via sum_range.
    pub fn sum_prefix(&self, i: usize) -> i64 {
        let _ = i;
        todo!("sum_prefix")
    }

    pub fn sum_range(&self, l: usize, r: usize) -> i64 {
        let _ = (l, r);
        todo!("sum_range")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bit() {
        let mut f = Fenwick::new(5);
        for (i, v) in [1, 2, 3, 4, 5].into_iter().enumerate() {
            f.add(i, v);
        }
        assert_eq!(f.sum_prefix(4), 15);
        assert_eq!(f.sum_range(1, 3), 9);
        f.add(2, 7);
        assert_eq!(f.sum_range(1, 3), 16);
    }
}
''',
            ),
            (
                "15_03_segtree",
                "15-03",
                '''//! Lab 15-03 — Segment tree range sum + point update

pub struct SegTree {
    // TODO
}

impl SegTree {
    pub fn from_slice(a: &[i64]) -> Self {
        let _ = a;
        todo!("from_slice")
    }

    pub fn update(&mut self, i: usize, val: i64) {
        let _ = (i, val);
        todo!("update")
    }

    /// Sum of inclusive range [l, r].
    pub fn query(&self, l: usize, r: usize) -> i64 {
        let _ = (l, r);
        todo!("query")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seg() {
        let mut st = SegTree::from_slice(&[1, 3, 5, 7, 9, 11]);
        assert_eq!(st.query(1, 3), 15);
        st.update(1, 10);
        assert_eq!(st.query(1, 3), 22);
    }
}
''',
            ),
        ],
    },
    {
        "dir": "16-string-algorithms",
        "pkg": "ds_16_string_algorithms",
        "title": "String Algorithms",
        "outcome": "KMP, Z-algorithm, border/prefix tables",
        "lesson": """# 16 — String Algorithms

Linear-time pattern matching beats naive O(nm).

## KMP

Prefix-function π; automaton that never rewinds text pointer wastefully.

## Z-algorithm

Z[i] = LCP of suffix i with whole string. Dual view of π.

## Also know

- Manacher (palindromes)
- Suffix array / SAM (later projects)
""",
        "labs": [
            (
                "16_01_kmp",
                "16-01",
                '''//! Lab 16-01 — KMP prefix function + search

/// π[i] = longest proper prefix that is also suffix of s[0..=i].
pub fn prefix_function(s: &str) -> Vec<usize> {
    let _ = s;
    todo!("prefix_function")
}

/// All start indices of pattern in text.
pub fn kmp_search(text: &str, pattern: &str) -> Vec<usize> {
    let _ = (text, pattern);
    todo!("kmp_search")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kmp() {
        assert_eq!(prefix_function("aabaaab"), vec![0, 1, 0, 1, 2, 2, 3]);
        assert_eq!(kmp_search("ababcababa", "aba"), vec![0, 5, 7]);
        assert_eq!(kmp_search("aaaa", "aa"), vec![0, 1, 2]);
    }
}
''',
            ),
            (
                "16_02_z_algo",
                "16-02",
                '''//! Lab 16-02 — Z-algorithm

/// Z[0] = 0 by convention here; Z[i] = LCP(s[i..], s).
pub fn z_function(s: &str) -> Vec<usize> {
    let _ = s;
    todo!("z_function")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn z() {
        assert_eq!(z_function("aaaa"), vec![0, 3, 2, 1]);
        assert_eq!(z_function("abacaba"), vec![0, 0, 1, 0, 3, 0, 1]);
    }
}
''',
            ),
            (
                "16_03_manacher_lite",
                "16-03",
                '''//! Lab 16-03 — Longest palindromic substring (any correct O(n²) or better)

pub fn longest_palindrome(s: &str) -> String {
    let _ = s;
    todo!("longest_palindrome")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pal() {
        let a = longest_palindrome("babad");
        assert!(a == "bab" || a == "aba");
        assert_eq!(longest_palindrome("cbbd"), "bb");
        assert_eq!(longest_palindrome("a"), "a");
    }
}
''',
            ),
        ],
    },
    {
        "dir": "17-math-bit",
        "pkg": "ds_17_math_bit",
        "title": "Math & Bit Twiddling",
        "outcome": "GCD/modpow, bit tricks, combinatorics basics",
        "lesson": """# 17 — Math & Bit Twiddling

Number theory + bits show up in contests and systems (flags, masks, popcount).

## Must-have

- Euclid GCD / Extended GCD
- Modular multiply & pow
- `n & (n-1)` clear lowest set bit
- Popcount, bit reverse tricks
- Sieve of Eratosthenes
""",
        "labs": [
            (
                "17_01_number_theory",
                "17-01",
                '''//! Lab 17-01 — GCD and modpow

pub fn gcd(mut a: i64, mut b: i64) -> i64 {
    let _ = (a, b);
    todo!("gcd")
}

/// (base^exp) % modulus  (modulus > 1, exp >= 0)
pub fn mod_pow(base: u64, exp: u64, modulus: u64) -> u64 {
    let _ = (base, exp, modulus);
    todo!("mod_pow")
}

/// Extended gcd: returns (g, x, y) with ax + by = g = gcd(a,b)
pub fn egcd(a: i64, b: i64) -> (i64, i64, i64) {
    let _ = (a, b);
    todo!("egcd")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nt() {
        assert_eq!(gcd(48, 18), 6);
        assert_eq!(gcd(0, 5), 5);
        assert_eq!(mod_pow(2, 10, 1000), 24);
        assert_eq!(mod_pow(3, 0, 7), 1);
        let (g, x, y) = egcd(30, 20);
        assert_eq!(g, 10);
        assert_eq!(30 * x + 20 * y, 10);
    }
}
''',
            ),
            (
                "17_02_bits",
                "17-02",
                '''//! Lab 17-02 — Bit tricks

pub fn is_power_of_two(n: u32) -> bool {
    let _ = n;
    todo!("is_power_of_two")
}

pub fn popcount(n: u32) -> u32 {
    let _ = n;
    todo!("popcount")
}

/// Single number that appears once; all others twice.
pub fn single_number(nums: &[i32]) -> i32 {
    let _ = nums;
    todo!("single_number")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bits() {
        assert!(is_power_of_two(1));
        assert!(is_power_of_two(16));
        assert!(!is_power_of_two(0));
        assert!(!is_power_of_two(12));
        assert_eq!(popcount(0b1011), 3);
        assert_eq!(single_number(&[4, 1, 2, 1, 2]), 4);
    }
}
''',
            ),
            (
                "17_03_sieve",
                "17-03",
                '''//! Lab 17-03 — Sieve: primes <= n

pub fn primes_upto(n: usize) -> Vec<usize> {
    let _ = n;
    todo!("primes_upto")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sieve() {
        assert_eq!(primes_upto(1), Vec::<usize>::new());
        assert_eq!(primes_upto(10), vec![2, 3, 5, 7]);
        assert_eq!(primes_upto(30).len(), 10);
    }
}
''',
            ),
        ],
    },
    {
        "dir": "18-systems-dsa",
        "pkg": "ds_18_systems_dsa",
        "title": "Systems DSA",
        "outcome": "LRU cache, rate limiter sketch, lock-free ideas — production structures",
        "lesson": """# 18 — Systems DSA

Structures you ship in services: caches, limiters, concurrent queues.

## LRU

HashMap + doubly linked list (in Rust: `HashMap` + index list or `LinkedHashMap` pattern with arenas).

## Rate limiting

Token bucket / sliding window counters.

## Concurrency (conceptual lab)

Understand why `Mutex<VecDeque>` vs lock-free; don’t invent atomics blindly.

## Expert bar

Complexity + correctness under eviction / capacity + API ergonomics.
""",
        "labs": [
            (
                "18_01_lru",
                "18-01",
                '''//! Lab 18-01 — LRU cache

pub struct LruCache {
    // TODO: capacity + map + order
}

impl LruCache {
    pub fn new(capacity: usize) -> Self {
        let _ = capacity;
        todo!("new")
    }

    pub fn get(&mut self, key: i32) -> i32 {
        let _ = key;
        todo!("get → value or -1")
    }

    pub fn put(&mut self, key: i32, value: i32) {
        let _ = (key, value);
        todo!("put")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lru() {
        let mut c = LruCache::new(2);
        c.put(1, 1);
        c.put(2, 2);
        assert_eq!(c.get(1), 1);
        c.put(3, 3); // evicts 2
        assert_eq!(c.get(2), -1);
        c.put(4, 4); // evicts 1
        assert_eq!(c.get(1), -1);
        assert_eq!(c.get(3), 3);
        assert_eq!(c.get(4), 4);
    }
}
''',
            ),
            (
                "18_02_rate_limiter",
                "18-02",
                '''//! Lab 18-02 — Token bucket rate limiter

pub struct TokenBucket {
    // TODO: capacity, refill_rate_per_sec, tokens, last_ts
}

impl TokenBucket {
    pub fn new(capacity: f64, refill_per_sec: f64) -> Self {
        let _ = (capacity, refill_per_sec);
        todo!("new — start full at t=0.0")
    }

    /// Attempt to take 1 token at time `t` (seconds, non-decreasing calls).
    pub fn allow(&mut self, t: f64) -> bool {
        let _ = t;
        todo!("allow")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bucket() {
        let mut b = TokenBucket::new(2.0, 1.0);
        assert!(b.allow(0.0));
        assert!(b.allow(0.0));
        assert!(!b.allow(0.0));
        assert!(b.allow(1.0)); // refilled 1
        assert!(!b.allow(1.0));
        assert!(b.allow(3.0)); // +2 tokens but cap 2, take 1
    }
}
''',
            ),
            (
                "18_03_uf_applications",
                "18-03",
                '''//! Lab 18-03 — Accounts merge style via Union-Find

/// accounts[i] = [name, email1, email2, ...]
/// Merge accounts sharing an email; return sorted emails per merged account
/// with name first. Outer order: sorted by first email.
pub fn accounts_merge(accounts: &[Vec<String>]) -> Vec<Vec<String>> {
    let _ = accounts;
    todo!("accounts_merge")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(xs: &[&str]) -> Vec<String> {
        xs.iter().map(|x| (*x).to_string()).collect()
    }

    #[test]
    fn merge() {
        let accounts = vec![
            s(&["John", "j@a.com", "j@b.com"]),
            s(&["John", "j@b.com", "j@c.com"]),
            s(&["Mary", "m@a.com"]),
            s(&["John", "j@d.com"]),
        ];
        let got = accounts_merge(&accounts);
        assert_eq!(
            got,
            vec![
                s(&["John", "j@a.com", "j@b.com", "j@c.com"]),
                s(&["John", "j@d.com"]),
                s(&["Mary", "m@a.com"]),
            ]
        );
    }
}
''',
            ),
        ],
    },
]


def write(path: Path, content: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    if path.exists():
        return
    path.write_text(content, encoding="utf-8")


def crate_cargo_toml(pkg: str) -> str:
    return f'''[package]
name = "{pkg}"
version = "0.1.0"
edition = "2021"
publish = false

[dependencies]
'''


def lib_rs(lab_mods: list[str]) -> str:
    lines = ["//! Lab crate — implement todo!() bodies until tests pass.", ""]
    for m in lab_mods:
        lines.append(f"pub mod {m};")
    lines.append("")
    return "\n".join(lines)


def main() -> None:
    members = []
    for mod in MODULES:
        members.append(mod["dir"])
        base = ROOT / mod["dir"]
        write(base / "Cargo.toml", crate_cargo_toml(mod["pkg"]))
        write(base / "LESSON.md", mod["lesson"])
        lab_mods = []
        for fname, _lab_id, body in mod["labs"]:
            lab_mods.append(f"lab_{fname}")
            write(base / "src" / f"lab_{fname}.rs", body)
        write(base / "src" / "lib.rs", lib_rs(lab_mods))

    workspace = f'''[workspace]
resolver = "2"
members = [
{chr(10).join(f'    "{m}",' for m in members)}
]

[workspace.package]
edition = "2021"
version = "0.1.0"
'''
    write(ROOT / "Cargo.toml", workspace)
    print(f"scaffolded {len(members)} modules at {ROOT}")


if __name__ == "__main__":
    main()
