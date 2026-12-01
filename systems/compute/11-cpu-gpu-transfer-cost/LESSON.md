# 11 — CPU↔GPU transfer cost

## Mental model

```
Time ≈ bytes/bandwidth + latency. Pageable pays a staging tax; pinned can DMA.
```

## Diagram

```text
  L1 → L2 → L3 → DRAM → disk / net
   │     (latency grows ~10× each hop)

  VA ──► page tables / TLB ──► PA
```

## Labs

- `11-01 PCIe budget`
- `11-02 Pinned vs pageable`

```bash
make lab ID=11-01
```

## Checkpoint

1. When does overlapping transfer with compute help?
2. Why is pinned usually faster for large H2D?

## Standards

- **PRIMARY:** Industry practice; PCI-SIG PCIe for transfer bounds
- See also track [REFERENCES.md](../REFERENCES.md)
