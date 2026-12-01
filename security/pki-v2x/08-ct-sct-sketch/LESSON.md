# 08 — CT SCT sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

**DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.**

## Mental model

Signed Certificate Timestamp fields as structured data.

## Diagram

```text
  SCT fields
       │
       ▼
  SCT completeness gate
```

## Labs

- `08-01` — SCT fields (`lab_08_01_sct_fields`)
- `08-02` — SCT completeness gate (`lab_08_02_sct_completeness_gate`)

```bash
make lab 08-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / validate / fail-closed only)?

## Standards

- **PRIMARY:** RFC 6962 Certificate Transparency
- See also track [REFERENCES.md](../REFERENCES.md)
