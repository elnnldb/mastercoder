# 14 — EXPLAIN cost sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Host-testable SQL/RDBMS **mental models** (no live Postgres required).
Industry vocabulary from Postgres docs and ANSI SQL/isolation.

## Mental model

EXPLAIN cost sketches compare seq scan vs index path using page and selectivity math.

## Diagram

```text
  cost(seq) ~= N_pages * seq_page_cost
  cost(idx) ~= log(N) * random + selectivity * N
  Planner picks cheaper sketch
```

## Labs

- `14-01` — Seq scan cost (`lab_14_01_seq_scan_cost`)
- `14-02` — Index vs seq (`lab_14_02_index_vs_seq`)

```bash
make lab 14-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep host-testable sketches (no live Postgres / no exploit kits)?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- See track [REFERENCES.md](../REFERENCES.md) and domain docs for this module
