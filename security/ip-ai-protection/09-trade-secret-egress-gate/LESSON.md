# 09 — Trade-secret egress gate

**DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.**

Host-testable IP protection / compliance engineering in Rust (fixtures/mocks).
Outcome: secret-pattern + destination allowlist.

## Mental model

Trade-secret egress gate.

## Diagram

```text
  outbound payload
         │
         ▼
  secret-pattern scan
         │
         ▼
  destination allowlist
         │
         ▼
  ALLOW / DENY_EGRESS
```

## Labs

- `09-01` — Secret-pattern detect (`lab_09_01_secret_pattern_detect`)
- `09-02` — Destination allowlist (`lab_09_02_destination_allowlist`)

```bash
make lab 09-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / compliance / fail-closed only — no piracy, DRM circumvention, or model-steal kits)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
