# 14 — Model-weight access control

**DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.**

Host-testable IP protection / compliance engineering in Rust (fixtures/mocks).
Outcome: who can export weights.

## Mental model

Model-weight access control.

## Diagram

```text
  export request
         │
         ▼
  role / clearance check
         │
         ▼
  weight export ACL
         │
         ▼
  ALLOW_EXPORT / DENY
```

## Labs

- `14-01` — Role → export permission (`lab_14_01_export_permission`)
- `14-02` — Export deny without clearance (`lab_14_02_export_clearance_gate`)

```bash
make lab 14-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / compliance / fail-closed only — no piracy, DRM circumvention, or model-steal kits)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
