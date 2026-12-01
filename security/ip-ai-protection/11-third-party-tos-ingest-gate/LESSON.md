# 11 — Third-party ToS ingest gate

**DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.**

Host-testable IP protection / compliance engineering in Rust (fixtures/mocks).
Outcome: scraping ToS risk flags — policy data, not scrape kit.

## Mental model

Third-party ToS ingest gate.

## Diagram

```text
  source + ToS flags
         │
         ▼
  risk flag evaluate
         │
         ▼
  ingest policy gate
         │
         ▼
  ALLOW / DENY / REVIEW
```

## Labs

- `11-01` — ToS risk flags (policy data) (`lab_11_01_tos_risk_flags`)
- `11-02` — Ingest allow/deny (`lab_11_02_ingest_allow_deny`)

```bash
make lab 11-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / compliance / fail-closed only — no piracy, DRM circumvention, or model-steal kits)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
