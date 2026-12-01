# 06 — MVCC visibility sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Host-testable SQL/RDBMS **mental models** (no live Postgres required).
Industry vocabulary from Postgres docs and ANSI SQL/isolation.

## Mental model

MVCC: each row version has xmin/xmax; a snapshot decides visibility without blocking readers on writers.

## Diagram

```text
  Tuple: (xmin, xmax, data)
  Snapshot: visible if created before snap and not deleted before snap
```

## Labs

- `06-01` — xmin/xmax (`lab_06_01_xmin_xmax`)
- `06-02` — Snapshot visible (`lab_06_02_snapshot_visible`)

```bash
make lab 06-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep host-testable sketches (no live Postgres / no exploit kits)?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- See track [REFERENCES.md](../REFERENCES.md) and domain docs for this module
