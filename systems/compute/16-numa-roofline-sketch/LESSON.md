> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production stacks.

# 16 — NUMA + roofline sketch

Performance hardcore work prices **remote memory** and checks whether a kernel is **memory-bound or compute-bound**. NUMA distance multiplies latency; roofline uses operational intensity (flops/byte).

## Mental model

**Local vs remote** DRAM access. **Roofline:** attainable flops = min(peak_flops, peak_bw × intensity).

## Diagram

```text
  CPU0 ── local ── Mem0
    │               │
   QPI/link        remote cost × factor
    │               │
  CPU1 ── local ── Mem1

  roofline:
    intensity = flops / bytes
    attained = min(peak_flops, peak_bw * intensity)
```

## Labs

- `16-01` — NUMA cost model
- `16-02` — Roofline attained FLOPS

```bash
make lab ID=16-01
```

## Common Mistakes

Ignoring first-touch placement; comparing only peak FLOPS; using bytes of cache traffic as DRAM bytes blindly.

## Checkpoint

1. What multiplies latency on remote NUMA access?
2. What is operational intensity?
3. When is a kernel memory-bound on the roofline?
4. How does this relate to false sharing (module 02)?

## Standards

- **PRIMARY:** Architecture manuals / HPC roofline (Williams et al.); NUMA Linux docs
- See also track [REFERENCES.md](../REFERENCES.md)
