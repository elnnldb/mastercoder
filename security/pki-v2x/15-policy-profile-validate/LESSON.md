# 15 — Policy profile validate

**DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.**

## Mental model

Profile gate: keyUsage + EKU + validity window.

## Diagram

```text
  Root CA (trust anchor)
       │ signs
       ▼
  Intermediate CA
       │ signs
       ▼
  End-entity cert (SAN / EKU)
       │
       ▼
  Verifier: path build + revoke check + purpose
```

## Labs

- `15-01` — keyUsage + EKU gate (`lab_15_01_key_usage_eku_gate`)
- `15-02` — Validity window (`lab_15_02_validity_window`)

```bash
make lab 15-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / validate / fail-closed only)?

## Standards

- **PRIMARY:** RFC 5280 keyUsage / EKU / validity
- See also track [REFERENCES.md](../REFERENCES.md)
