# 15 — Eval leakage prevention

**DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.**

> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Host-testable IP protection / compliance engineering in Rust (fixtures/mocks).
Outcome: test set contamination check sketch.

## Mental model

Eval leakage prevention.

## Diagram

```text
  train / candidate item
         │
         ▼
  test-set membership sketch
         │
         ▼
  contamination?
         │
         ▼
  CLEAN / LEAK / BLOCK
```

## Labs

- `15-01` — Test-set membership check (`lab_15_01_testset_membership`)
- `15-02` — Contamination gate (`lab_15_02_contamination_gate`)

```bash
make lab 15-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / compliance / fail-closed only — no piracy, DRM circumvention, or model-steal kits)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
