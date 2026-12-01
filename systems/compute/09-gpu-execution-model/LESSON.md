# 09 — GPU execution model

## Mental model

```
Warps are lockstep; divergence serializes lanes. Grids cover N with blocks.
```

## Rules that matter

1. Know the latency ladder before optimizing code.
2. Batch, coalesce, and keep critical sections short.
3. Budgets and benches gate delivery (host sims — no CUDA required).

## Diagram

```text
  L1 → L2 → L3 → DRAM → disk / net
   │     (latency grows ~10× each hop)

  VA ──► page tables / TLB ──► PA
```

## Labs

- `09-01 Warp sim`
- `09-02 Block/grid`

```bash
make lab ID=09-01
```

## Lab protocol

Study, run green, blank, rebuild. See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. Why does a half-diverged warp take two passes?
2. How many blocks cover N=1000 with block_dim=256?
3. What happens when global_id >= N?

## Standards

- **PRIMARY:** Khronos Vulkan/OpenCL; CUDA (NVIDIA)
- See also track [REFERENCES.md](../REFERENCES.md)
