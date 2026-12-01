# 01 — Relational algebra sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Host-testable SQL/RDBMS **mental models** (no live Postgres required).
Industry vocabulary from Postgres docs and ANSI SQL/isolation.

## Mental model

Relational algebra: select (filter), project (columns), join — the skeleton under SQL.

## Diagram

```text
  Relation R(a,b) --filter--> rows --project--> cols
                     \
                      equijoin S --> joined tuples
```

## Labs

- `01-01` — Select & project (`lab_01_01_select_project`)
- `01-02` — Join op (`lab_01_02_join_op`)

```bash
make lab 01-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep host-testable sketches (no live Postgres / no exploit kits)?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- See track [REFERENCES.md](../REFERENCES.md) and domain docs for this module
