# 06 — Sorting

Sorting is a reduction target. Know invariants, stability, and lower bound `Ω(n log n)` for comparison sorts.

## Implement & compare

| Algo | Avg | Worst | Stable | Extra mem |
|------|-----|-------|--------|-----------|
| Merge | n log n | n log n | yes | O(n) |
| Quick | n log n | n² | no | O(log n) |
| Heap | n log n | n log n | no | O(1) |
| Counting | n+k | n+k | yes | O(k) |

Rust: `slice::sort` (stable) vs `sort_unstable`.

## Standards

**PRIMARY:** CLRS (*Introduction to Algorithms*) + [IEEE 754](https://standards.ieee.org/ieee/754/6210/) for numeric/FP labs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
