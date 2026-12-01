# 05 — Sigstore verify sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

**DEFENSIVE / AUTHORIZED LAB ONLY — host-testable CI/CD & supply-chain policy sketches. No bypass of real signing infrastructure or production admission controllers.**

Verification structure: signature present, then identity (issuer/subject) allowlist — no key forge in labs.

## Mental model

signature present + identity allowlist

## Diagram

```text
  artifact + sig?
        │ no → FAIL
        ▼ yes
  identity (issuer, subject)
        │
        ▼
   allowlist match? ──no──► FAIL
        │ yes
        ▼
       PASS (structure)
```

## Labs

- `05-01` — Signature present (`lab_05_01_signature_present`)
- `05-02` — Identity allowlist (`lab_05_02_identity_allowlist`)

```bash
make lab 05-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary?

## Standards

- **PRIMARY:** Sigstore / Fulcio identity concepts (structure only)
- See also track [REFERENCES.md](../REFERENCES.md)
