# 04 — Model card IP fields

**DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.**

Host-testable IP protection / compliance engineering in Rust (fixtures/mocks).
Outcome: intended use / training summary / restrictions.

## Mental model

Model card IP fields.

## Diagram

```text
  model card draft
         │
         ▼
  intended use + train summary
         │
         ▼
  restrictions present?
         │
         ▼
  publish / block
```

## Labs

- `04-01` — Intended use + training summary (`lab_04_01_intended_use_training`)
- `04-02` — Restrictions gate (`lab_04_02_restrictions_gate`)

```bash
make lab 04-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / compliance / fail-closed only — no piracy, DRM circumvention, or model-steal kits)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
