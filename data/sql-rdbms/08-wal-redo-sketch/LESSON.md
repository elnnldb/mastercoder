# 08 — WAL redo sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Host-testable SQL/RDBMS **mental models** (no live Postgres required).
Industry vocabulary from Postgres docs and ANSI SQL/isolation.

## Mental model

Write-Ahead Logging: log intent before data page change so crash recovery can redo.

## Diagram

```text
  WAL rule: append log record (LSN) BEFORE mutating page
  Crash: redo from last checkpoint LSN forward
```

## Labs

- `08-01` — Log before data (`lab_08_01_log_before_data`)
- `08-02` — Redo apply (`lab_08_02_redo_apply`)

```bash
make lab 08-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep host-testable sketches (no live Postgres / no exploit kits)?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- See track [REFERENCES.md](../REFERENCES.md) and domain docs for this module
