# 07 — Binary Search

Binary search is about a **monotonic predicate**, not just “find in sorted array.” Off-by-one bugs ship as wrong pagination, broken rate tiers, and silent “cannot find” in interviews. Write invariants; treat mid as a decision, not a guess.

## Templates

- Find exact
- Lower bound (first `>= x`)
- Upper bound (first `> x`)
- Maximize/minimize `mid` where `feasible(mid)`

Off-by-one is the boss fight. Write invariants in comments.

## Diagram

```text
Lower bound (first >= x):
  lo=0, hi=n   // answer in [lo,hi)
  while lo < hi:
    mid = lo + (hi-lo)/2
    if a[mid] < x: lo = mid+1
    else:          hi = mid
  → lo

Search on answer (monotone feasible):
  speed: 1 -------- mid -------- max
  feasible?  F F F   T T T T T
             ↑ last F   first T = answer

Rotated:
  [4 5 6 7 0 1 2]  one half always sorted — pick side with target
```

## Labs

- `lab_07_01_bounds` — lower / upper bound
- `lab_07_02_search_answer` — binary search on answer (e.g. Koko)
- `lab_07_03_rotated` — search rotated sorted (distinct)

```bash
cargo lab 07-01
```

## Common mistakes

`mid = (lo+hi)/2` overflow on huge indices (use `lo + (hi-lo)/2`); updating the wrong bound so the loop never shrinks; searching a non-monotone predicate.

## Checkpoint

1. State the loop invariant for lower bound on `[lo, hi)`.
2. What makes “search on answer” valid (property of `feasible`)?
3. In a rotated array with distinct keys, how do you know which half is sorted?
4. Exact find vs lower bound — when do they return different indices?
5. Why is overflow-safe mid computation worth caring about in Rust `usize`?

## Standards

**PRIMARY:** CLRS (*Introduction to Algorithms*) + [IEEE 754](https://standards.ieee.org/ieee/754/6210/) for numeric/FP labs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
