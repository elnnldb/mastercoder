# 10 — Employee AI-use policy

**DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.**

Host-testable IP protection / compliance engineering in Rust (fixtures/mocks).
Outcome: approved tools / shadow-AI deny.

## Mental model

Employee AI-use policy.

## Diagram

```text
  tool request
         │
         ▼
  approved catalog?
         │
         ▼
  shadow / unapproved → DENY
         │
         ▼
  ALLOW_APPROVED
```

## Labs

- `10-01` — Approved tools catalog (`lab_10_01_approved_tools_catalog`)
- `10-02` — Shadow-AI deny (`lab_10_02_shadow_ai_deny`)

```bash
make lab 10-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / compliance / fail-closed only — no piracy, DRM circumvention, or model-steal kits)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
