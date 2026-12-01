# 06 — Sorting

Sorting is a reduction target. Know invariants, stability, and lower bound `Ω(n log n)` for comparison sorts. Wrong algo in prod (unstable where order of ties matters; quadratic worst case on nearly-sorted adversarial input) silently corrupts rankings or burns CPU.

## Implement & compare

| Algo | Avg | Worst | Stable | Extra mem |
|------|-----|-------|--------|-----------|
| Merge | n log n | n log n | yes | O(n) |
| Quick | n log n | n² | no | O(log n) |
| Heap | n log n | n log n | no | O(1) |
| Counting | n+k | n+k | yes | O(k) |

Rust: `slice::sort` (stable) vs `sort_unstable`.

## Diagram

```text
Mergesort divide:
        [5 2 4 1]
       /         \
   [5 2]         [4 1]
   /   \         /   \
 [5]  [2]     [4]   [1]
   \   /         \   /
   [2 5]         [1 4]
       \         /
        [1 2 4 5]

Quicksort partition (Lomuto):
  [≤p | >p | unp…]  pivot lands at final index
```

## Labs

- `lab_06_01_mergesort` — stable divide-and-conquer
- `lab_06_02_quicksort` — Hoare or Lomuto partition
- `lab_06_03_counting_sort` — non-neg keys ≤ max_val

```bash
cargo lab 06-01
```

## Checkpoint

1. Why is Ω(n log n) a lower bound for comparison sorts?
2. When must you prefer stable sort over `sort_unstable`?
3. What inputs push quicksort toward O(n²), and how do you mitigate?
4. When does counting sort beat mergesort?
5. Merge step: which pointer advances when keys are equal (for stability)?

## Standards

**PRIMARY:** CLRS (*Introduction to Algorithms*) + [IEEE 754](https://standards.ieee.org/ieee/754/6210/) for numeric/FP labs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
