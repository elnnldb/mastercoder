# 13 — V2X CRL / MA

**DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.**

## Mental model

CRL and Misbehavior Authority report structures — defensive catalog.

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

- `13-01` — V2X CRL structure (`lab_13_01_v2x_crl_structure`)
- `13-02` — MA report catalog (`lab_13_02_ma_report_catalog`)

```bash
make lab 13-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / validate / fail-closed only)?

## Standards

- **PRIMARY:** SCMS MA / CRL concepts (industry)
- See also track [REFERENCES.md](../REFERENCES.md)
