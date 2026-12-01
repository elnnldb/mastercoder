# Compute Master — memory, I/O, CPU, GPU

Latency hierarchy → virtual memory → caches → arenas → I/O → CPU pipelines/SIMD →
atomics → GPU warps/coalesce/transfers (simulated) → profiling → benches →
contention → delivery budgets.

Language: **C11** for memory/CPU/IO; **Python 3** for GPU host sims (no CUDA).

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)

```bash
cd mastercoder/compute
make venv                       # once — pytest for GPU modules
make test                       # all C + Python labs
make lab ID=00-01               # one C lab
make lab ID=09-01               # one Python lab
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [Latency hierarchy](./00-latency-hierarchy/) | Cost ladder |
| 01 | [Virtual memory](./01-virtual-memory-pages/) | Pages + TLB model |
| 02 | [Cache lines](./02-cache-lines-false-sharing/) | Padding + false sharing |
| 03 | [Arenas](./03-allocation-arenas/) | Bump + scoped reset |
| 04 | [Blocking vs async](./04-io-blocking-vs-async/) | Overlap + reactor queue |
| 05 | [I/O batching](./05-io-throughput-batching/) | Amortize syscalls |
| 06 | [Branches](./06-cpu-pipelines-branch/) | Branchy vs branchless |
| 07 | [SIMD model](./07-simd-mental-model/) | Width + portable loops |
| 08 | [Concurrency](./08-concurrency-cpu/) | Atomics + release/acquire |
| 09 | [GPU execution](./09-gpu-execution-model/) | Warps + grids (Python) |
| 10 | [GPU coalesce](./10-gpu-memory-coalesce-sketch/) | Transactions + banks |
| 11 | [CPU↔GPU cost](./11-cpu-gpu-transfer-cost/) | PCIe + pinned |
| 12 | [Profiling](./12-profiling-counters-sketch/) | Rates + roofline |
| 13 | [Bench harness](./13-xp-bench-harness/) | Timer + stats |
| 14 | [Contention](./14-production-contention/) | Lock util + backlog |
| 15 | [Perf budgets](./15-delivery-perf-budgets/) | p99 + regression gate |

## Capstones

See [`projects/`](./projects/).

## Rules

- Measure with a budget; don't tune vibes.
- Prefer locality and batching before clever asm.
- GPU labs are **host simulations** — mental models, not CUDA drivers.
