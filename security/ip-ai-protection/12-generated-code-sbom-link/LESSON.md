# 12 — Generated-code SBOM link

**DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.**

Host-testable IP protection / compliance engineering in Rust (fixtures/mocks).
Outcome: AI-assisted commit → attribution required.

## Mental model

Generated-code SBOM link.

## Diagram

```text
  AI-assisted commit
         │
         ▼
  attribution record
         │
         ▼
  SBOM / provenance link
         │
         ▼
  accept / block merge
```

## Labs

- `12-01` — AI-assisted commit attribution (`lab_12_01_ai_commit_attribution`)
- `12-02` — Attribution required gate (`lab_12_02_attribution_required_gate`)

```bash
make lab 12-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / compliance / fail-closed only — no piracy, DRM circumvention, or model-steal kits)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
