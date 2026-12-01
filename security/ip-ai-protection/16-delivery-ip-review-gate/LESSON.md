# 16 — Delivery IP review gate

**DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.**

Host-testable IP protection / compliance engineering in Rust (fixtures/mocks).
Outcome: release blocked without IP checklist.

## Mental model

Delivery IP review gate.

## Diagram

```text
  release candidate
         │
         ▼
  IP checklist complete?
         │
         ▼
  fail-closed review
         │
         ▼
  SHIP / BLOCK
```

## Labs

- `16-01` — IP checklist items (`lab_16_01_ip_checklist_items`)
- `16-02` — Release blocked without checklist (`lab_16_02_release_blocked_gate`)

```bash
make lab 16-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / compliance / fail-closed only — no piracy, DRM circumvention, or model-steal kits)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
