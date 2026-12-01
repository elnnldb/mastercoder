# 00 — Latency hierarchy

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
  register < L1 < L2 < L3 < DRAM < SSD < net
     ~1ns    ~ns   ~10ns ~40ns  ~100ns  ~µs   ~ms

  closer / smaller / faster ←――――――――――→ farther / larger / slower
```

## Labs

- `00-01 Latency table`
- `00-02 Access cost rank`

```bash
make lab ID=00-01
```

## Lab protocol

Study, run green, blank, rebuild. See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. Which tier of the hierarchy does this lab exercise?
2. What metric proves an optimization worked?
3. How does this show up in production?

## Standards

- **PRIMARY:** Industry practice; CPU vendor optimization manuals
- See also track [REFERENCES.md](../REFERENCES.md)
