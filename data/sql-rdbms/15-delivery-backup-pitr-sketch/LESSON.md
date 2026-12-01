# 15 — Delivery: backup & PITR


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Host-testable SQL/RDBMS **mental models** (no live Postgres required).
Industry vocabulary from Postgres docs and ANSI SQL/isolation.

## Mental model

Base backup + continuous WAL shipping enable point-in-time recovery (PITR).

## Diagram

```text
  Base backup @ LSN_b  +  shipped WAL segments
  PITR: restore base -> replay WAL until target time/LSN
```

## Labs

- `15-01` — Base backup (`lab_15_01_base_backup`)
- `15-02` — WAL ship mental (`lab_15_02_wal_ship_mental`)

```bash
make lab 15-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep host-testable sketches (no live Postgres / no exploit kits)?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- See track [REFERENCES.md](../REFERENCES.md) and domain docs for this module
