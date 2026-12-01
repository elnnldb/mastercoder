# 11 — ETSI ITS cert sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

**DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.**

## Mental model

ETSI TS 103 097 / 102 941 enrollment concepts as data.

## Diagram

```text
  engagement request
       │
       ▼
  written authorization + scope / RoE
       │
       ├── in-scope  → proceed (logging / evidence)
       └── out-of-scope → STOP
```

## Labs

- `11-01` — Enrollment concepts (`lab_11_01_etsi_enrollment_concepts`)
- `11-02` — Authorization ticket fields (`lab_11_02_authorization_ticket_fields`)

```bash
make lab 11-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / validate / fail-closed only)?

## Standards

- **PRIMARY:** ETSI TS 103 097; ETSI TS 102 941
- See also track [REFERENCES.md](../REFERENCES.md)
