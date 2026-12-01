# 05 — Output filter — copyright suspect

**DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.**

Host-testable IP protection / compliance engineering in Rust (fixtures/mocks).
Outcome: quote-length / known-phrase gate.

## Mental model

Output filter — copyright suspect.

## Diagram

```text
  model output
         │
         ▼
  quote length check
         │
         ▼
  known-phrase match
         │
         ▼
  PASS / BLOCK
```

## Labs

- `05-01` — Quote-length gate (`lab_05_01_quote_length_gate`)
- `05-02` — Known-phrase gate (`lab_05_02_known_phrase_gate`)

```bash
make lab 05-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / compliance / fail-closed only — no piracy, DRM circumvention, or model-steal kits)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
