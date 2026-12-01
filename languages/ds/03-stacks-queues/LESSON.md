# 03 — Stacks & Queues

LIFO / FIFO + monotonic tricks unlock next-greater, histogram, sliding window maximum. In systems, ring buffers bound memory for pipelines; in interviews, missing the monotonic stack turns O(n) into O(n²) nested scans.

## Must-know

- Min stack: O(1) getMin with aux stack
- Monotonic increasing/decreasing stack
- Circular buffer / `VecDeque`
- Queue via two stacks

## Diagram

```text
Min stack (value | running min):
  push 3 → [(3,3)]
  push 5 → [(3,3),(5,3)]
  push 2 → [(3,3),(5,3),(2,2)]
  get_min → 2   pop → min becomes 3

Monotonic decreasing (next greater):
  scan L→R; while top < a[i]: pop → a[i] is next greater
  stack keeps candidates in decreasing order

Ring buffer (cap=4):
  [ _ | a | b | c ]   head=1 tail=0 (mod 4)
         ↑head   ↑tail wrap
```

## Labs

- `lab_03_01_min_stack` — O(1) get_min
- `lab_03_02_monotonic` — next greater element
- `lab_03_03_ring_buffer` — fixed-capacity queue

```bash
cargo lab 03-01
```

## Rust notes

- `Vec` as stack; `VecDeque` for deque / ring
- Store indices on monotonic stacks to recover positions

## Checkpoint

1. When do you pop from a monotonic decreasing stack while scanning left→right?
2. How does an aux stack keep `get_min` O(1) across push/pop?
3. Ring buffer: how do head/tail distinguish empty vs full at same index?
4. Queue via two stacks — amortized cost of enqueue/dequeue?
5. Why is sliding-window maximum a deque problem, not a heap-only one?

## Standards

**PRIMARY:** CLRS (*Introduction to Algorithms*) + [IEEE 754](https://standards.ieee.org/ieee/754/6210/) for numeric/FP labs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
