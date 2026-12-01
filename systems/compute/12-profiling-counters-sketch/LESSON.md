# 12 — Profiling counters


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

## Mental model

```
Performance is hierarchy + locality + contention — measure before guessing.
```

## Rules that matter

1. Know the latency ladder before optimizing code.
2. Batch, coalesce, and keep critical sections short.
3. Budgets and benches gate delivery (C11 host self-tests).

## Diagram

```text
  L1 → L2 → L3 → DRAM → disk / net
   │     (latency grows ~10× each hop)

  VA ──► page tables / TLB ──► PA
```

## Labs

- `12-01 Counter sample`
- `12-02 Roofline point`

```bash
make lab ID=12-01
```

## Lab protocol

Study, run green, blank, rebuild. See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. Which tier of the hierarchy does this lab exercise?
2. What metric proves an optimization worked?
3. How does this show up in production?

## Standards

- **PRIMARY:** PMU docs; Linux perf_event
- See also track [REFERENCES.md](../REFERENCES.md)
