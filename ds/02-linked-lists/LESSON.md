# 02 — Linked Lists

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

## Standards

**PRIMARY:** CLRS (*Introduction to Algorithms*) + [IEEE 754](https://standards.ieee.org/ieee/754/6210/) for numeric/FP labs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
