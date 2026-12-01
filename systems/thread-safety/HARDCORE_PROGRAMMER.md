# Hardcore map — thread-safety

Focus: Thread safety — data race vs race condition, lock order, deadlock wait-for graph, RwLock, atomics happens-before, MPMC sketch, false sharing pads, cancel/barrier, Treiber+ABA tag, delivery gate.

```
00 → 01 → 02 → 03 → 04 → 05 → 06 → 07 → 08 → 09 → 10 → 11 → 12 → 13
```
