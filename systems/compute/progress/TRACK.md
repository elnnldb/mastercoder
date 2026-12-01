# Progress tracker

Mark `[x]` when green **and** you can explain without looking.

## 00 — Latency hierarchy (C)
- [ ] 00-01 Latency table
- [ ] 00-02 Access cost rank

## 01 — Virtual memory & pages (C)
- [ ] 01-01 Page round
- [ ] 01-02 TLB miss model

## 02 — Cache lines & false sharing (C)
- [ ] 02-01 Cache line pad
- [ ] 02-02 False sharing sketch

## 03 — Allocation arenas (C)
- [ ] 03-01 Arena bump
- [ ] 03-02 Arena reset

## 04 — Blocking vs async I/O (C)
- [ ] 04-01 Sync vs async model
- [ ] 04-02 Reactor queue

## 05 — I/O throughput & batching (C)
- [ ] 05-01 Batch amortize
- [ ] 05-02 Syscall budget

## 06 — CPU pipelines & branches (C)
- [ ] 06-01 Branchy sum
- [ ] 06-02 Branchless select

## 07 — SIMD mental model (C)
- [ ] 07-01 Scalar vs width
- [ ] 07-02 Portable vec loop

## 08 — CPU concurrency (C)
- [ ] 08-01 Atomic counter
- [ ] 08-02 Memory order sketch

## 09 — GPU execution model (C host)
- [ ] 09-01 Warp sim
- [ ] 09-02 Block/grid

## 10 — GPU memory coalesce (C host)
- [ ] 10-01 Coalesce access
- [ ] 10-02 Bank conflict

## 11 — CPU↔GPU transfer cost (C host)
- [ ] 11-01 PCIe budget
- [ ] 11-02 Pinned vs pageable

## 12 — Profiling counters (C)
- [ ] 12-01 Counter sample
- [ ] 12-02 Roofline point

## 13 — XP bench harness (C)
- [ ] 13-01 Bench timer
- [ ] 13-02 Stats summary

## 14 — Production contention (C)
- [ ] 14-01 Lock hold time
- [ ] 14-02 Queue backlog

## 15 — Delivery perf budgets (C)
- [ ] 15-01 Budget check
- [ ] 15-02 Regression gate

## Capstones
- [ ] latency-budget-sheet
- [ ] arena-http-sketch
- [ ] warp-coalesce-sim
- [ ] bench-harness-kit
- [ ] perf-regression-gate
