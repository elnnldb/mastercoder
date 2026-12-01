# 11 — Migrations version gate

Host-testable SQL/RDBMS **mental models** (no live Postgres required).
Industry vocabulary from Postgres docs and ANSI SQL/isolation.

## Mental model

Migrations are a versioned ledger; gate applies only the next monotonic version.

## Diagram

```text
  schema_migrations(version)
  gate: apply only if next == current+1 (monotonic)
```

## Labs

- `11-01` — Version table (`lab_11_01_version_table`)
- `11-02` — Gate apply (`lab_11_02_gate_apply`)

```bash
make lab 11-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep host-testable sketches (no live Postgres / no exploit kits)?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- See track [REFERENCES.md](../REFERENCES.md) and domain docs for this module
