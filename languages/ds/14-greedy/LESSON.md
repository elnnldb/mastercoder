# 14 — Greedy

Greedy works when local choice extends to global optimum — prove with exchange / stay-ahead. Blind greed ships wrong schedules and empty gas tanks; interviewers expect a proof sketch or a tiny counterexample when it fails.

## Hits

- Interval scheduling (earliest finish)
- Jump game / jump II
- Gas station circuit
- Huffman (priority queue)

Counterexample instinct: if greedy fails a tiny case, stop.

## Diagram

```text
Interval scheduling (earliest finish):
  ----]
     ----]
  --]           ← pick earliest end, drop overlaps
        ----]
  selected: 1st & 4th

Jump game II (greedy reach):
  i: 0 1 2 3 4
  a: 2 3 1 1 4
  cur_end / farthest window → steps++

Gas station:
  gas[i]-cost[i] gains; if total < 0 impossible
  tank dips below 0 → start = i+1; reset tank
```

## Labs

- `lab_14_01_intervals` — earliest-finish selection
- `lab_14_02_jump` — reachability / min jumps
- `lab_14_03_gas_station` — circuit start index

```bash
cargo lab 14-01
```

## Checkpoint

1. Why does earliest-finish maximize the count of non-overlapping intervals?
2. Jump game: what invariant does `farthest` maintain?
3. Gas station: why does a unique start exist when total ≥ 0 (classic setting)?
4. Give a tiny counterexample where “pick largest first” fails for intervals.
5. Exchange argument vs stay-ahead — one sentence each.

## Standards

**PRIMARY:** CLRS (*Introduction to Algorithms*) + [IEEE 754](https://standards.ieee.org/ieee/754/6210/) for numeric/FP labs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
