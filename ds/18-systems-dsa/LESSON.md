# 18 — Systems DSA

Structures you ship in services: caches, limiters, concurrent queues.

## LRU

HashMap + doubly linked list (in Rust: `HashMap` + index list or `LinkedHashMap` pattern with arenas).

## Rate limiting

Token bucket / sliding window counters.

## Concurrency (conceptual lab)

Understand why `Mutex<VecDeque>` vs lock-free; don’t invent atomics blindly.

## Expert bar

Complexity + correctness under eviction / capacity + API ergonomics.
