# Hardcore programmer alignment — Compute

Not “buy a bigger GPU.” **Reason about locality, bandwidth, and contention** —
latency ladders, cache lines, arenas, async I/O, pipelines, atomics, and
GPU warp/coalesce/transfer models on the host.

| Hardcore trait | How this track trains it |
|----------------|--------------------------|
| Mental models | Latency hierarchy, roofline, warps |
| Failure-first | False sharing, saturated locks, PCIe stalls |
| Ownership | Perf budgets as release gates |
| Testability | Microbench harness + stats |
| Delivery | Regression gates on p99 |
| Security | (adjacent) avoid unbounded queues |

## Explicit non-goals

- Real CUDA/OpenCL driver work (use C11 host sims)
- Vendor-specific asm required to pass labs
- Premature optimization without a budget
