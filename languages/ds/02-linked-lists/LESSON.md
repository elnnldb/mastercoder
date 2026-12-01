# 02 — Linked Lists

In Rust, singly linked lists teach `Option<Box<Node>>` ownership. Prefer `Vec` in production unless you need O(1) splice with a cursor. Interviews still love Floyd, reverse, and merge — and they expose pointer bugs that become use-after-free in unmanaged languages.

## Classics

- Reverse iterative & recursive
- Detect cycle (Floyd)
- Merge two sorted lists
- Find middle (slow/fast)
- Remove nth from end

## Diagram

```text
Singly list:
  head → [a|•]→ [b|•]→ [c|•]→ None

Floyd (cycle):
  slow ──▶ node
  fast ────▶▶ node   meet ⇒ cycle
  (no meet ⇒ terminal)

Reverse (iterative):
  prev  curr  next
   • ← [a] → [b] → [c]
        take next; rewire curr→prev; advance
```

## Labs

- `lab_02_01_list_basics` — build / reverse with `Box`
- `lab_02_02_cycle_middle` — Floyd + middle (index ring)
- `lab_02_03_merge` — merge two sorted lists

```bash
cargo lab 02-01
```

## Rust traps

- Cannot have two `&mut` to neighbors easily — redesign or use indices/`unsafe`/arena
- `take()` on `Option` is your friend for rewiring
- Index-based “lists” dodge Rc for cycle tests

## Checkpoint

1. Why does Floyd’s tortoise/hare detect a cycle without extra O(n) memory?
2. How does `Option::take` help reverse without cloning nodes?
3. Dummy-head merge: what empty-list cases disappear?
4. When would you still pick a linked structure over `Vec` in Rust?
5. Finding middle: where does slow land on even-length lists (define your convention)?

## Standards

**PRIMARY:** CLRS (*Introduction to Algorithms*) + [IEEE 754](https://standards.ieee.org/ieee/754/6210/) for numeric/FP labs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
