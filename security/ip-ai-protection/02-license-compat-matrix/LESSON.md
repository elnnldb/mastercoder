# 02 — License compatibility matrix

**DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.**

Host-testable IP protection / compliance engineering in Rust (fixtures/mocks).
Outcome: SPDX express → conflict detect.

## Mental model

License compatibility matrix.

## Diagram

```text
  SPDX expression
         │
         ▼
  parse / normalize
         │
         ▼
  compat matrix lookup
         │
         ▼
  OK / CONFLICT
```

## Labs

- `02-01` — SPDX express parse (`lab_02_01_spdx_express_parse`)
- `02-02` — Compat conflict detect (`lab_02_02_compat_conflict_detect`)

```bash
make lab 02-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / compliance / fail-closed only — no piracy, DRM circumvention, or model-steal kits)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
