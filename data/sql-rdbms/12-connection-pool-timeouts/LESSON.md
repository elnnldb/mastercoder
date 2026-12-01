# 12 — Connection pool timeouts

Host-testable SQL/RDBMS **mental models** (no live Postgres required).
Industry vocabulary from Postgres docs and ANSI SQL/isolation.

## Mental model

Pools bound open connections; acquire must time out rather than hang forever.

## Diagram

```text
  Pool[capacity]: acquire -> conn | wait
  Timeout: if wait > T -> AcquireTimeout (fail closed)
```

## Labs

- `12-01` — Pool acquire (`lab_12_01_pool_acquire`)
- `12-02` — Acquire timeout (`lab_12_02_acquire_timeout`)

```bash
make lab 12-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep host-testable sketches (no live Postgres / no exploit kits)?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- See track [REFERENCES.md](../REFERENCES.md) and domain docs for this module
