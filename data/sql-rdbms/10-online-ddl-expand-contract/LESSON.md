# 10 — Online DDL expand/contract

Host-testable SQL/RDBMS **mental models** (no live Postgres required).
Industry vocabulary from Postgres docs and ANSI SQL/isolation.

## Mental model

Online DDL expand/contract: add nullable → backfill → constrain, avoiding long exclusive locks.

## Diagram

```text
  Expand -> Contract (online DDL):
  1) ADD NULLABLE col   2) backfill   3) ADD constraint / NOT NULL
```

## Labs

- `10-01` — Add nullable (`lab_10_01_add_nullable`)
- `10-02` — Backfill & constrain (`lab_10_02_backfill_constrain`)

```bash
make lab 10-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep host-testable sketches (no live Postgres / no exploit kits)?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- See track [REFERENCES.md](../REFERENCES.md) and domain docs for this module
