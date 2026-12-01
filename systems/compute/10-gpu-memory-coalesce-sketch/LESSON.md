# 10 — GPU memory coalesce sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

## Mental model

```
Consecutive addresses → fewer memory transactions. Bank conflicts serialize shared loads.
```

## Diagram

```text
  L1 → L2 → L3 → DRAM → disk / net
   │     (latency grows ~10× each hop)

  VA ──► page tables / TLB ──► PA
```

## Labs

- `10-01 Coalesce access`
- `10-02 Bank conflict`

```bash
make lab ID=10-01
```

## Checkpoint

1. Why does stride-1 touch fewer segments than stride-32?
2. What is conflict degree for indices `{0,32,64}` with 32 banks?

## Standards

- **PRIMARY:** Vendor GPU programming guides
- See also track [REFERENCES.md](../REFERENCES.md)
