# 01 — Ownership & training-data provenance

**DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.**

Host-testable IP protection / compliance engineering in Rust (fixtures/mocks).
Outcome: dataset license → allow/deny train gate.

## Mental model

Ownership & training-data provenance.

## Diagram

```text
  dataset source
         │
         ▼
  license + provenance record
         │
         ▼
  train policy gate
         │
         ▼
  ALLOW_TRAIN / DENY_TRAIN
```

## Labs

- `01-01` — Dataset license record (`lab_01_01_dataset_license_record`)
- `01-02` — Allow/deny train gate (`lab_01_02_train_allow_deny_gate`)

```bash
make lab 01-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / compliance / fail-closed only — no piracy, DRM circumvention, or model-steal kits)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
