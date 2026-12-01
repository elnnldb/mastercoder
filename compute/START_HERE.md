# Start here

Goal: **hardcore mastery** of compute performance — memory hierarchy, I/O,
CPU pipelines/SIMD/concurrency, and GPU execution models (host-simulated).

Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## How this track teaches

Labs are **complete worked examples**. C labs assert in `main`; GPU modules use pytest.
No empty TODOs. No real CUDA required.

1. Read `LESSON.md`
2. Run green (`make test`)
3. Study WHY comments
4. Blank bodies; rebuild blind
5. Mark `progress/TRACK.md` only when you can teach

## Session 1

```bash
cd mastercoder/compute
make venv          # for GPU python labs
make lab ID=00-01
```

## Path

```
00–05   latency, VM, caches, arenas, I/O
06–08   branches, SIMD mental model, atomics
09–11   GPU warps/coalesce/PCIe (Python sims)
12–15   profiling, benches, contention, budgets
projects/  proof
```

## Next action

Open `00-latency-hierarchy/lab_00_01_latency_table.c`, run green, then wipe and rebuild.
