# 10 — SIMD NEON sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

## Mental model

```
C calls into .S under AAPCS64; registers and stack are the ABI contract.
```

## Rules that matter

1. Trace registers on paper before changing code.
2. Keep SP 16-byte aligned across calls.
3. Darwin C symbols need `_` in `.S`.

## Diagram

```text
  L1 → L2 → L3 → DRAM → disk / net
   │     (latency grows ~10× each hop)

  VA ──► page tables / TLB ──► PA
```

## Labs

- `10-01` — NEON vadd4
- `10-02` — NEON scale

```bash
make lab ID=10-01
```

## Lab protocol

Study, run green, blank, rebuild. See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. Which registers carry the first two integer args?
2. What must a nonleaf function preserve about LR?
3. Why does Darwin decorate C symbols with `_`?

## Standards

- **PRIMARY:** Arm ARM — Advanced SIMD (NEON)
- See also track [REFERENCES.md](../REFERENCES.md)
