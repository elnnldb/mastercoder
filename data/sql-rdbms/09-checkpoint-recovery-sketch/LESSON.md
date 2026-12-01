# 09 — Checkpoint & recovery


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Host-testable SQL/RDBMS **mental models** (no live Postgres required).
Industry vocabulary from Postgres docs and ANSI SQL/isolation.

## Mental model

Checkpoints bound how far redo must go; recovery starts at the checkpoint LSN.

## Diagram

```text
  Checkpoint records min recovery LSN
  Recover: load base pages -> redo WAL >= checkpoint LSN
```

## Labs

- `09-01` — Checkpoint LSN (`lab_09_01_checkpoint_lsn`)
- `09-02` — Recover from checkpoint (`lab_09_02_recover_from_checkpoint`)

```bash
make lab 09-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep host-testable sketches (no live Postgres / no exploit kits)?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- See track [REFERENCES.md](../REFERENCES.md) and domain docs for this module
