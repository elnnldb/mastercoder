# 05 — Transactions & isolation

Host-testable SQL/RDBMS **mental models** (no live Postgres required).
Industry vocabulary from Postgres docs and ANSI SQL/isolation.

## Mental model

Isolation levels trade anomalies vs concurrency; name the anomalies ANSI forbids at each level.

## Diagram

```text
  Isolation: READ COMMITTED < REPEATABLE READ < SERIALIZABLE
  Anomalies: dirty read / non-repeatable / phantom / write skew
```

## Labs

- `05-01` — RC vs RR (`lab_05_01_read_committed_vs_repeatable`)
- `05-02` — Anomaly catalog (`lab_05_02_anomaly_catalog`)

```bash
make lab 05-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep host-testable sketches (no live Postgres / no exploit kits)?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- See track [REFERENCES.md](../REFERENCES.md) and domain docs for this module
