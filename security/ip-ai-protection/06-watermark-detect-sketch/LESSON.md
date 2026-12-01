# 06 — Watermark detect sketch

**DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.**

> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Host-testable IP protection / compliance engineering in Rust (fixtures/mocks).
Outcome: bit pattern / statistical mark fields as data.

## Mental model

Watermark detect sketch.

## Diagram

```text
  marked artifact fields
         │
         ▼
  bit pattern / stats fields
         │
         ▼
  detect sketch
         │
         ▼
  PRESENT / ABSENT / UNKNOWN
```

## Labs

- `06-01` — Bit-pattern mark fields (`lab_06_01_bit_pattern_mark`)
- `06-02` — Statistical mark fields (`lab_06_02_statistical_mark_fields`)

```bash
make lab 06-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / compliance / fail-closed only — no piracy, DRM circumvention, or model-steal kits)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
