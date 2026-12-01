# 03 — Joins: nested-loop & hash


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Host-testable SQL/RDBMS **mental models** (no live Postgres required).
Industry vocabulary from Postgres docs and ANSI SQL/isolation.

## Mental model

Physical joins: nested-loop (simple) vs hash (build+probe) — same result, different cost.

## Diagram

```text
  Nested loop: for each l in L: for each r in R: if eq emit
  Hash join:   build hash(R) then probe with L
```

## Labs

- `03-01` — Nested-loop join (`lab_03_01_nested_loop_join`)
- `03-02` — Hash join sketch (`lab_03_02_hash_join_sketch`)

```bash
make lab 03-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep host-testable sketches (no live Postgres / no exploit kits)?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- See track [REFERENCES.md](../REFERENCES.md) and domain docs for this module
