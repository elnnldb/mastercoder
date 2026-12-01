# 00 — IP / AI mindset

**DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.**

Host-testable IP protection / compliance engineering in Rust (fixtures/mocks).
Outcome: copyright/patent/trade-secret/trademark vs AI outputs; fail-closed publish gates.

## Mental model

IP / AI mindset.

## Diagram

```text
  IP claim / AI output
         │
         ▼
  classify right (©/patent/TS/™)
         │
         ▼
  publish gate (fail-closed)
         │
         ▼
  allow / deny / review
```

## Labs

- `00-01` — IP kinds vs AI outputs (`lab_00_01_ip_kinds_vs_ai`)
- `00-02` — Fail-closed publish gates (`lab_00_02_publish_fail_closed`)

```bash
make lab 00-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / compliance / fail-closed only — no piracy, DRM circumvention, or model-steal kits)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
