# 09 — Heaps

Priority queue: extract-min/max in O(log n). Binary heap over `Vec`. Schedulers, merge-k streams, and top-k dashboards depend on this; interviews punish O(n log n) full sorts when a size-k heap suffices.

Rust: `BinaryHeap` is max-heap; use `Reverse` for min-heap.

## Patterns

- Top-k with size-k heap
- Merge k sorted lists
- Running median (two heaps)

## Diagram

```text
Max-heap as array (1-based mental model):
           9
         /   \
        5     8
       / \   /
      3   4 7
  idx: 1 2 3 4 5 6
  parent(i)=i/2; left=2i; right=2i+1

Top-k (min-heap of size k):
  if x > heap.min: pop min, push x
  heap holds the k largest

Median (two heaps):
  max-heap (low half) | min-heap (high half)
  balance sizes → median at tops
```

## Labs

- `lab_09_01_binary_heap` — sift up/down / extract
- `lab_09_02_top_k` — bounded heap selection
- `lab_09_03_median` — dual-heap running median

```bash
cargo lab 09-01
```

## Checkpoint

1. Why is `BinaryHeap` max-heap by default, and how do you get min-heap?
2. Top-k: why a size-k *min*-heap tracks the k largest?
3. Dual-heap median: what rebalance rule keeps halves valid?
4. Heapify vs n inserts — asymptotic difference?
5. When is a sorted `Vec` / `BTree` better than a heap?

## Standards

**PRIMARY:** CLRS (*Introduction to Algorithms*) + [IEEE 754](https://standards.ieee.org/ieee/754/6210/) for numeric/FP labs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
