# 09 — GPU execution model

## Mental model

```
Performance is hierarchy + locality + contention — measure before guessing.
```

## Rules that matter

1. Know the latency ladder before optimizing code.
2. Batch, coalesce, and keep critical sections short.
3. Budgets and benches gate delivery (Python host sims (no CUDA)).

## Labs

- `09-01 Warp sim`
- `09-02 Block/grid`

```bash
make lab ID=09-01
```

## Lab protocol

Study, run green, blank, rebuild. See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. Which tier of the hierarchy does this lab exercise?
2. What metric proves an optimization worked?
3. How does this show up in production?
